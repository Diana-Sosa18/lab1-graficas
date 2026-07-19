use crate::framebuffer::Framebuffer;
use crate::line::draw_line;

pub fn draw_polygon_border(fb: &mut Framebuffer, points: &[(i32, i32)], color: (u8, u8, u8)) {
    let n = points.len();
    for i in 0..n {
        let (x0, y0) = points[i];
        let (x1, y1) = points[(i + 1) % n]; 
        draw_line(fb, x0, y0, x1, y1, color.0, color.1, color.2);
    }
}

pub fn fill_shape(fb: &mut Framebuffer, contours: &[Vec<(i32, i32)>], color: (u8, u8, u8)) {
    let mut edges: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut y_min = i32::MAX;
    let mut y_max = i32::MIN;

    for contour in contours {
        let n = contour.len();
        for i in 0..n {
            let (x0, y0) = contour[i];
            let (x1, y1) = contour[(i + 1) % n];
            if y0 != y1 {
                edges.push((x0 as f64, y0 as f64, x1 as f64, y1 as f64));
                y_min = y_min.min(y0.min(y1));
                y_max = y_max.max(y0.max(y1));
            }
        }
    }

    for y in y_min..=y_max {
        let y_sample = y as f64 + 0.5;

        let mut cruces: Vec<f64> = Vec::new();
        for &(x0, y0, x1, y1) in &edges {
            let (y_lo, y_hi) = if y0 < y1 { (y0, y1) } else { (y1, y0) };
            if y_sample >= y_lo && y_sample < y_hi {
                let t = (y_sample - y0) / (y1 - y0);
                let x = x0 + t * (x1 - x0);
                cruces.push(x);
            }
        }

        cruces.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut i = 0;
        while i + 1 < cruces.len() {
            let x_inicio = cruces[i].round() as i32;
            let x_fin = cruces[i + 1].round() as i32;
            for x in x_inicio..=x_fin {
                fb.set_pixel(x, y, color.0, color.1, color.2);
            }
            i += 2;
        }
    }
}

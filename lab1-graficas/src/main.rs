mod framebuffer;
mod line;
mod polygon;

use framebuffer::Framebuffer;
use polygon::{draw_polygon_border, fill_shape};

fn main() {
    let width = 800;
    let height = 450;
    let blanco = (255, 255, 255);
    let negro = (0, 0, 0);

    let mut fb = Framebuffer::new(width, height, blanco);

    let poligono1 = vec![
        (165, 380), (185, 360), (180, 330), (207, 345), (233, 330),
        (230, 360), (250, 380), (220, 385), (205, 410), (193, 383),
    ];

    let poligono2 = vec![
        (321, 335), (288, 286), (339, 251), (374, 302),
    ];

    let poligono3 = vec![
        (377, 249), (411, 197), (436, 249),
    ];

    let poligono4 = vec![
        (413, 177), (448, 159), (502, 88), (553, 53), (535, 36), (676, 37),
        (660, 52), (750, 145), (761, 179), (672, 192), (659, 214), (615, 214),
        (632, 230), (580, 230), (597, 215), (552, 214), (517, 144), (466, 180),
    ];

    let poligono5 = vec![
        (682, 175), (708, 120), (735, 148), (739, 170),
    ];

    let color1 = ((80, 170, 220), negro);   
    let color2 = ((240, 150, 60), negro);  
    let color3 = ((140, 90, 200), negro);   
    let color4 = ((240, 210, 60), negro);   

    fill_shape(&mut fb, &[poligono1.clone()], color1.0);
    draw_polygon_border(&mut fb, &poligono1, color1.1);

    fill_shape(&mut fb, &[poligono2.clone()], color2.0);
    draw_polygon_border(&mut fb, &poligono2, color2.1);

    fill_shape(&mut fb, &[poligono3.clone()], color3.0);
    draw_polygon_border(&mut fb, &poligono3, color3.1);

    fill_shape(&mut fb, &[poligono4.clone(), poligono5.clone()], color4.0);
    draw_polygon_border(&mut fb, &poligono4, color4.1);
    draw_polygon_border(&mut fb, &poligono5, negro); 

    let img = image::RgbImage::from_raw(width as u32, height as u32, fb.pixels.clone())
        .expect("no se pudo crear la imagen");
    img.save("out.png").expect("no se pudo guardar out.png");

    println!("out.png generado ({}x{})", width, height);
}


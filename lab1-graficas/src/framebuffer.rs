pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>, 
}

impl Framebuffer {
    pub fn new(width: usize, height: usize, bg: (u8, u8, u8)) -> Framebuffer {
        let mut fb = Framebuffer {
            width,
            height,
            pixels: vec![0; width * height * 3],
        };
        for i in 0..(width * height) {
            fb.pixels[i * 3] = bg.0;
            fb.pixels[i * 3 + 1] = bg.1;
            fb.pixels[i * 3 + 2] = bg.2;
        }
        fb
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let pos = (y as usize * self.width + x as usize) * 3;
        self.pixels[pos] = r;
        self.pixels[pos + 1] = g;
        self.pixels[pos + 2] = b;
    }
}

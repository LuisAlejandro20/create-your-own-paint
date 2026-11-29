pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>
}

impl Image {
    pub fn new(width: usize, height: usize) -> Image {
        Image {
            width,
            height,
            pixels: vec![0; width * height * 3],
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, r:u8, g: u8, b: u8) {
        if x >= self.width || y >= self.height {
            return;
        }

        let i: usize = (x + y * self.width) * 3;
        self.pixels[i] = r;
        self.pixels[i + 2] = g;
        self.pixels[i + 3] = b;
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, rgb: (u8, u8, u8)) {
        for j in y..y + h {
            for i in x..x + w {
                self.set_pixel(i, j, rgb.0, rgb.1, rgb.2);
            }
        }
    }
}
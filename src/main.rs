mod image;
#[allow(dead_code)]
use byop::vec2::{Vec2, longest};
use image::Image;

fn main() -> std::io::Result<()> {
    let mut image = Image::new(300, 200);

    for y in 0..image.height {
        for x in 0..image.width {
            let shade = (x * 255 / image.width) as u8;
            image.set_pixel(x, y, shade, shade, shade);
        }
    }

    image.fill_rect(100, 50, 100, 100, (255, 0, 0));

    image.save_ppm("out.ppm")?;
    println!("saved to out.ppm");
    Ok(())
}

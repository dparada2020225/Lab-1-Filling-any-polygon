mod draw;
mod fill;
mod geometry;

use image::{Rgb, RgbImage};

const WIDTH: u32 = 800;
const HEIGHT: u32 = 450;

fn main() {
    let img = RgbImage::from_pixel(WIDTH, HEIGHT, Rgb([255, 255, 255]));
    img.save("out.png").expect("no se pudo guardar out.png");
    println!("out.png generado correctamente ({WIDTH}x{HEIGHT})");
}

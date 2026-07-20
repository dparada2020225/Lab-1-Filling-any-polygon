use crate::geometry::Contour;
use image::RgbImage;

/// Draws the closed outline of a contour using Bresenham's line algorithm.
pub fn draw_outline(contour: &Contour, color: [u8; 3], img: &mut RgbImage) {
    let n = contour.len();
    for i in 0..n {
        let p1 = contour[i];
        let p2 = contour[(i + 1) % n];
        draw_line(p1, p2, color, img);
    }
}

fn draw_line((x0, y0): (f64, f64), (x1, y1): (f64, f64), color: [u8; 3], img: &mut RgbImage) {
    let mut x0 = x0.round() as i64;
    let mut y0 = y0.round() as i64;
    let x1 = x1.round() as i64;
    let y1 = y1.round() as i64;

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    let (width, height) = (img.width() as i64, img.height() as i64);

    loop {
        if x0 >= 0 && x0 < width && y0 >= 0 && y0 < height {
            img.put_pixel(x0 as u32, y0 as u32, image::Rgb(color));
        }
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

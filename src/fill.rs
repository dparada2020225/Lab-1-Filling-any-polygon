use crate::geometry::Shape;
use image::RgbImage;

/// Fills a shape (potentially with holes) using the scanline algorithm with
/// the even-odd rule. All contours of the shape share the same edge table,
/// so an inner contour (a hole) simply adds two extra crossings per scanline
/// that "close" the fill before it reaches the hole's interior.
pub fn scanline_fill(shape: &Shape, img: &mut RgbImage) {
    let (width, height) = (img.width() as i64, img.height() as i64);

    let mut ymin = f64::MAX;
    let mut ymax = f64::MIN;
    for contour in &shape.contours {
        for &(_, y) in contour {
            ymin = ymin.min(y);
            ymax = ymax.max(y);
        }
    }

    let y_start = ymin.floor().max(0.0) as i64;
    let y_end = ymax.ceil().min(height as f64) as i64;

    for y in y_start..y_end {
        let scan_y = y as f64 + 0.5;
        let mut intersections: Vec<f64> = Vec::new();

        for contour in &shape.contours {
            let n = contour.len();
            for i in 0..n {
                let (x1, y1) = contour[i];
                let (x2, y2) = contour[(i + 1) % n];

                if y1 == y2 {
                    continue;
                }

                let (lo, hi, x_lo, x_hi) = if y1 < y2 {
                    (y1, y2, x1, x2)
                } else {
                    (y2, y1, x2, x1)
                };

                if scan_y >= lo && scan_y < hi {
                    let t = (scan_y - lo) / (hi - lo);
                    let x = x_lo + t * (x_hi - x_lo);
                    intersections.push(x);
                }
            }
        }

        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut pair = 0;
        while pair + 1 < intersections.len() {
            let x_start = intersections[pair].round().max(0.0) as i64;
            let x_end = intersections[pair + 1].round().min(width as f64) as i64;
            for x in x_start..x_end {
                img.put_pixel(x as u32, y as u32, image::Rgb(shape.fill));
            }
            pair += 2;
        }
    }
}

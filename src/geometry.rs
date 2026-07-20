pub type Point = (f64, f64);
pub type Contour = Vec<Point>;

pub struct Shape {
    pub contours: Vec<Contour>,
    pub fill: [u8; 3],
    pub stroke: [u8; 3],
}

impl Shape {
    pub fn new(contours: Vec<Contour>, fill: [u8; 3], stroke: [u8; 3]) -> Self {
        Shape { contours, fill, stroke }
    }
}

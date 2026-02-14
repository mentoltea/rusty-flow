#[derive(Clone)]
pub struct Matrix<T: Clone> {
    data: Box<[T]>,
    width: u32,
    height: u32,
}

impl<'matrix, T: Clone> Matrix<T> {
    pub fn new(width: u32, height: u32, value: T) -> Self {
        let new = Matrix {
            data: vec![value; usize::try_from(width*height).unwrap()].into_boxed_slice(),
            width: width,
            height: height,
        };
        return new;
    }

    pub fn at(self: & Self, x: u32, y: u32) -> & T {
        let index = (y as usize)*(self.width as usize) + (x as usize);
        return & self.data[index];
    }

    pub fn at_mut(self: & mut Self, x: u32, y: u32) -> & mut T {
        let index = (y as usize)*(self.width as usize) + (x as usize);
        return & mut self.data[index];
    }
}
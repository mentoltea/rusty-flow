use std::{ops::{Add, Div, Mul, Sub}};

use image::{Rgba, Rgb};

pub struct ColorRGB<T> {
    r: T,
    g: T,
    b: T,
}

impl<T> ColorRGB<T> {
    fn new(r: T, g: T, b: T) -> Self {
        let new = ColorRGB::<T> {
            r: r, g: g, b: b
        };
        return new;
    }
}

impl<T> From<Rgb<u8>> for ColorRGB<T> 
where T: From<u8> + Div<f32, Output = T> 
{
    fn from(value: Rgb<u8>) -> Self {
        let r = (T::from(value[0])) / 255.0;
        let g = (T::from(value[1])) / 255.0;
        let b = (T::from(value[2])) / 255.0;
        
        return ColorRGB::<T>::new(r, g, b);
    }
}

impl<T> From<Rgba<u8>> for ColorRGB<T> 
where T: From<u8> + Div<f32, Output = T>
{
    fn from(value: Rgba<u8>) -> Self {
        let r = (T::from(value[0])) / 255.0;
        let g = (T::from(value[1])) / 255.0;
        let b = (T::from(value[2])) / 255.0;
        
        return ColorRGB::<T>::new(r, g, b);
    }
}

impl<T> Into<Rgb<u8>> for ColorRGB<T> 
where T: PartialOrd + Mul<f32, Output = T> + Into<f32> 
{
    fn into(self) -> Rgb<u8> {
        let r_f32: f32 = self.r.into();
        let g_f32: f32 = self.g.into();
        let b_f32: f32 = self.b.into();
        
        let r = ((r_f32 * 255.0).clamp(0.0, 255.0)) as u8;
        let g = ((g_f32 * 255.0).clamp(0.0, 255.0)) as u8;
        let b = ((b_f32 * 255.0).clamp(0.0, 255.0)) as u8;

        return Rgb::<u8>([r, g, b]);
    }
}
impl<T> Into<Rgba<u8>> for ColorRGB<T> 
where T: PartialOrd + Mul<f32, Output = T> + Into<f32> 
{
    fn into(self) -> Rgba<u8> {
        let r_f32: f32 = self.r.into();
        let g_f32: f32 = self.g.into();
        let b_f32: f32 = self.b.into();
        
        let r = ((r_f32 * 255.0).clamp(0.0, 255.0)) as u8;
        let g = ((g_f32 * 255.0).clamp(0.0, 255.0)) as u8;
        let b = ((b_f32 * 255.0).clamp(0.0, 255.0)) as u8;

        return Rgba::<u8>([r, g, b, 255]);
    }
}

impl<T: Add<T, Output = T> > Add for ColorRGB<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        return Self::new(self.r+rhs.r, self.g+rhs.g, self.b+rhs.b);
    }
}

impl<T: Sub<T, Output = T>> Sub for ColorRGB<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        return Self::new(self.r - rhs.r, self.g - rhs.g, self.b - rhs.b);        
    }
}

impl<T: Copy + Mul<T, Output=T> > Mul<T> for ColorRGB<T> {
    type Output = Self;
    
    fn mul(self, rhs: T) -> Self::Output {
        return Self::new(self.r * rhs, self.g * rhs, self.b * rhs);        
    }
}
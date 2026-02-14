use image::{DynamicImage, GenericImage, GenericImageView, Rgba};

use crate::image::color::ColorRGB;

use super::matrix::Matrix;

fn avg_diff_3x3(first: &DynamicImage, second:&DynamicImage, x: u32, y: u32) -> f32 {
    let mut sum = 0.0;

    for dx in -1..1 as i32 {
        for dy in -1..1 as i32 {
            let mut cx = x as i32 + dx;
            let mut cy = y as i32 + dy;
            if cx < 0 || cx >= first.width() as i32 { cx = x as i32;}
            if cy < 0 || cy >= first.height() as i32 { cy = y as i32;}

            let pixel1 = first.get_pixel(cx as u32, cy as u32);
            let pixel2 = second.get_pixel(cx as u32, cy as u32);

            let gray1:f32 = ( pixel1[0] as f32 + pixel1[1] as f32 + pixel1[2] as f32 ) / 3.0;
            let gray2:f32 = ( pixel2[0] as f32 + pixel2[1] as f32 + pixel2[2] as f32 ) / 3.0;

            let norm_gray1 = gray1 / 255.0;
            let norm_gray2 = gray2 / 255.0;

            // -1 - 1
            sum += norm_gray1 - norm_gray2;
        }
    }
    
    sum = (sum) / 9.0;

    return sum;
}

fn difference(first: &DynamicImage, second: & DynamicImage) -> Matrix<f32> {
    let mut result = Matrix::<f32>::new(
        first.width(), 
        second.width(), 
        0.0
    );

    for x in 0..first.width() {
        for y in 0..first.height() {
            let diff = avg_diff_3x3(first, second, x, y);
            *result.at_mut(x, y) = diff;
        }
    }
    return  result;
}

pub fn apply_algorythm(
    first: & DynamicImage, 
    first_index: u32, 
    second: & DynamicImage,
    second_index: u32, 
    frame_count: u32
) -> DynamicImage {

    assert_eq!(first.width(), second.width());
    assert_eq!(first.height(), second.height());

    print!("\r{}/{}\n", first_index+1, frame_count);

    let mut result = DynamicImage::new_rgb8(first.width(), first.height());
    // let mut result = first.clone();
    
    let diff = difference(first, second);

    for x in 0..first.width() {
        for y in 0..first.height() {
            // let mut c = ColorRGB::<f32>::from(result.get_pixel(x, y));
            // c = c * 0.35;
            // result.put_pixel(x, y, c.into());

            let diff = *diff.at(x, y);
            if diff > 0.15 {
                let color1 = ColorRGB::<f32>::from(first.get_pixel(x, y));
                let color2 = ColorRGB::<f32>::from(second.get_pixel(x, y));

                let t = (diff + 1.0)/2.0;

                let final_color = color1*(1.0-t) + color2*t;
                let pixel: Rgba<u8> = final_color.into();

                result.put_pixel(x, y, pixel);
            }
        }
    }

    result = result.fast_blur(0.5);

    return result;
}
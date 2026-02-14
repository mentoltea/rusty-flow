use image::{ImageReader};
use crate::image::algorythm::apply_algorythm;

pub fn open_edit_save(
    indir: String,
    index1: u32, index2: u32, 
    outdir: String,
    total: u32
) -> () {

    let mut first_path = indir.clone();
    first_path.push_str(&(index1 +1).to_string());
    first_path.push_str(".png");
    // println!("{}", first_path);

    let mut second_path = indir.clone();
    second_path.push_str(&(index2 +1).to_string());
    second_path.push_str(".png");
    // println!("{}", first_path);

    let mut edited_path = outdir.clone();
    edited_path.push_str(&(index1 +1).to_string());
    edited_path.push_str(".png");

    let first_image = ImageReader::open(first_path).unwrap().decode().unwrap();
    let second_image = ImageReader::open(second_path).unwrap().decode().unwrap();

    let edited = apply_algorythm(
        &first_image, index1,
        &second_image, index2,
        total);

    edited.save(edited_path).unwrap();
}
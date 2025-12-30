use std::{error::Error};

use nokhwa::{Camera, pixel_format::RgbFormat, utils::{CameraIndex, RequestedFormat, RequestedFormatType}};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // first camera in system
    let index = CameraIndex::Index(0); 

    use embedded_fps::{FPS, StdClock};
    let std_clock = StdClock::default();
    let mut fps_counter = embedded_fps::FPS::<60, _>::new(std_clock);
    let rec = rerun::RecordingStreamBuilder::new("rerun_example_minimal").spawn()?;
    
    let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);

    // make the camera
    let mut camera = Camera::new(index, requested).unwrap();
    camera.open_stream().unwrap();

    println!("{}", camera.camera_format());

    loop {
        let frame = camera.frame().unwrap();   
        let decoded: image::ImageBuffer<image::Rgb<u8>, Vec<u8>> = frame.decode_image::<RgbFormat>().unwrap();

        let w = decoded.width();
        let h = decoded.height();
        let img = decoded.into_raw();
        
        // println!("{:?}", img);

        let _ = rec.log(
            "camera/image", 
            &rerun::Image::from_color_model_and_bytes(
                img, 
                [w, h], 
                rerun::ColorModel::RGB, 
                rerun::ChannelDatatype::U8
            ))?;

        println!("{}", fps_counter.tick());

        
    }
}

use std::{error::Error};
use rand::Rng;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {

    use embedded_fps::{FPS, StdClock};
    let std_clock = StdClock::default();
    let mut fps_counter = embedded_fps::FPS::<60, _>::new(std_clock);
    let rec = rerun::RecordingStreamBuilder::new("rerun_example_minimal").spawn()?;
    
    // Generate a single random image outside the loop
    let w = 1920u32;
    let h = 1080u32;
    let mut rng = rand::thread_rng();
    let img: Vec<u8> = (0..(w * h * 3))
        .map(|_| rng.r#gen::<u8>())
        .collect();

    println!("Generated random image: {}x{}", w, h);

    let frame_duration = tokio::time::Duration::from_millis(1000 / 60); // 16.67ms for 60 FPS

    loop {
        let frame_start = tokio::time::Instant::now();
        
        // Log the same random image in each iteration
        let _ = rec.log(
            "camera/image", 
            &rerun::Image::from_color_model_and_bytes(
                img.clone(), 
                [w, h], 
                rerun::ColorModel::RGB, 
                rerun::ChannelDatatype::U8
            ))?;

        println!("{}", fps_counter.tick());

        // Calculate remaining time to maintain 60 FPS
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            tokio::time::sleep(frame_duration - elapsed).await;
        }
        
    }
}

use flager::Parser;
use rusty_apple::art::{process_image_ascii, process_image_emoji};

#[tokio::main]
async fn main() {
    let parser = Parser::new();
    let tp = parser.parse(&rusty_apple::TYPE).unwrap();
    let color: String = parser.parse(&rusty_apple::COLOR).unwrap();
    let video_width = parser.parse(&rusty_apple::VIDEO_WIDTH).unwrap();
    let video_height: u32 = parser.parse(&rusty_apple::VIDEO_HEIGHT).unwrap();
    let processfn = match color.as_str() {
        "ascii" => process_image_ascii,
        "emoji" => process_image_emoji,
        _ => panic!("wrong color"),
    };
    match tp.as_str() {
        "tty" => rusty_apple::tty::run(video_width, video_height, processfn),
        "tg" => rusty_apple::tg::run(video_width, video_height).await,
        _ => panic!("wrong type"),
    }
    ffmpeg_next::init().unwrap();
}

use minifb::{Key, Window, WindowOptions};

use crate::graphic::{canvas::Canvas, color::Color};

mod graphic;
mod math;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    // 创建画布
    let mut canvas = match Canvas::new(WIDTH, HEIGHT) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("创建画布失败: {}", e);
            return;
        }
    };

    // 2. 创建窗口
    let mut window = Window::new(
        "Minifb - 按 ESC 退出",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap();
    window.set_target_fps(60);

    // 3. 主循环
    while window.is_open() && !window.is_key_down(Key::Escape) {
        canvas.clear_color(Color::BLACK);
		canvas.draw_line_dda((100,100),(200,200),Color::GREEN).unwrap();
		canvas.draw_line_dda((200,200),(300,300),Color::RED);


		
        // 将缓冲区的内容刷新到窗口上
        window
            .update_with_buffer(canvas.as_ref(), WIDTH, HEIGHT)
            .unwrap();
    }
}

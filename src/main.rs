use minifb::{Key, Window, WindowOptions};

use crate::graphic::{canvas::Canvas, color::Color};

mod graphic;
mod math;

const WIDTH: usize = 1200;
const HEIGHT: usize = 800;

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

        canvas.draw_wireframe_triangle((-200, -250), (200, 50), (20, 250), Some(Color::RED)).unwrap();

        // 将缓冲区的内容刷新到窗口上
        window
            .update_with_buffer(canvas.as_ref(), WIDTH, HEIGHT)
            .unwrap();
    }
}

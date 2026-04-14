use minifb::{Key, Window, WindowOptions};

mod math;
mod graphic;


const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    // 1. 创建一个像素缓冲区，大小是 width * height
    //    颜色格式为 0xAARRGGBB (u32)
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
	
    // 2. 创建窗口
    let mut window = Window::new(
        "Minifb - 按 ESC 退出",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ).unwrap();
	window.set_target_fps(60);
		
	
    // 3. 主循环
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // 在这里绘制：直接修改 buffer 里的像素
        // 例如，在坐标 (100, 100) 画一个红色像素点
        let x = 100;
        let y = 100;
        let index = y * WIDTH + x;
        buffer[index] = 0x00FF0000; // 红色 (ARGB格式)
        // 将缓冲区的内容刷新到窗口上
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}

use crate::math::{self, *};



// DDA
pub fn DDA(x0:f32,y0:f32,x1:f32,y1:f32) -> ()
{
	let mut x = x0;
	let mut y = y0;

	//计算增量
	let dx = x1 - x0;
	let dy = y1 - y0;
	
	//确定步长 选择dx或者dy中较大的绝对值
	let steps = math::max(dx.abs(),dy.abs()) as i32;
	
	//计算单位增量
	let x_inc : f32 = (dx / steps as f32);
	let y_inc : f32 = (dy / steps as f32);

	for _ in 0..steps {
		
	}

	
	
}














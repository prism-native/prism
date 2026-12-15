mod keyboard;
mod pointer;

pub use keyboard::handle_keyboard;
pub use pointer::{
    handle_cursor_moved, handle_mouse_left_pressed, handle_mouse_right_pressed, handle_mouse_wheel,
};

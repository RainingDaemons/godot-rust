use godot::classes::Input;
use godot::prelude::*;
use godot::classes::Sprite2D;
use godot::classes::ISprite2D;

#[derive(GodotClass)]
#[class(base=Sprite2D)]
struct Player {
    base: Base<Sprite2D>
}

#[godot_api]
impl ISprite2D for Player {
    fn init(base: Base<Sprite2D>) -> Self {
        godot_print!("Hello world from Rust Godot!"); // Prints to the Godot console
        
        Self {base}
    }

    fn process(&mut self, delta: f64) {
        let input = Input::singleton();
        let mut velocity = Vector2::new(0.0, 0.0);

        if input.is_action_pressed("move_up"){
            velocity.y -= 1.0;
        }
        if input.is_action_pressed("move_down"){
            velocity.y += 1.0;
        }
        if input.is_action_pressed("move_right"){
            velocity.x += 1.0;
        }
        if input.is_action_pressed("move_left"){
            velocity.x -= 1.0;
        }

        let pos = self.base().get_position();
        self.base_mut().set_position(pos + velocity);
    }
}

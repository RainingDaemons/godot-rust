use godot::classes::Input;
use godot::prelude::*;
use godot::classes::{CharacterBody3D, ICharacterBody3D};

#[derive(GodotClass)]
#[class(base=CharacterBody3D)]
struct Player3D {
    base: Base<CharacterBody3D>,
    speed: f32
}

#[godot_api]
impl ICharacterBody3D for Player3D {
    fn init(base: Base<CharacterBody3D>) -> Self {
        Self {
            base,
            speed: 40.0,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let input = Input::singleton();
        let mut direction = Vector3::ZERO;

        if input.is_action_pressed("move_right"){
            direction.x += 1.0;
        }
        if input.is_action_pressed("move_left"){
            direction.x -= 1.0;
        }
        if input.is_action_pressed("move_back"){
            direction.z += 1.0;
        }
        if input.is_action_pressed("move_forward"){
            direction.z -= 1.0;
        }

        // Normalize the direction
        if direction != Vector3::ZERO {
            direction = direction.normalized();

            // Rotate the player to face the movement direction
            let mut pivot = self
                .base()
                .get_node_as::<Node3D>("Pivot");

            let basis = Basis::looking_at(-direction);
            pivot.set_basis(basis);
        }

        let mut velocity = self.base().get_velocity();
        velocity.x = direction.x * self.speed;
        velocity.z = direction.z * self.speed;

        // Moving the Character
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }
}

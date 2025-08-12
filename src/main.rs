//! Shows how to render simple primitive shapes with a single color.
//!
//! You can toggle wireframes with the space bar except on wasm. Wasm does not support
//! `POLYGON_MODE_LINE` on the gpu.

use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::sprite::{Wireframe2dConfig, Wireframe2dPlugin};

mod ga2;
mod multivector;
mod transform_conversion;

fn main() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins,
        #[cfg(not(target_arch = "wasm32"))]
        Wireframe2dPlugin,
    ))
    .add_systems(Startup, setup);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, toggle_wireframe);
    app.add_systems(Update, gravity);

    app.run();
}

const X_EXTENT: f32 = 900.;

#[derive(Component)]
struct Mass;

#[derive(Component)]
struct Velocity(Vec2);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let shapes = [
        meshes.add(Circle::new(50.0)),
        meshes.add(CircularSector::new(50.0, 1.0)),
        meshes.add(CircularSegment::new(50.0, 1.25)),
        meshes.add(Ellipse::new(25.0, 50.0)),
        meshes.add(Annulus::new(25.0, 50.0)),
        meshes.add(Capsule2d::new(25.0, 50.0)),
        meshes.add(Rhombus::new(75.0, 100.0)),
        meshes.add(Rectangle::new(50.0, 100.0)),
        meshes.add(RegularPolygon::new(50.0, 6)),
        meshes.add(Triangle2d::new(
            Vec2::Y * 50.0,
            Vec2::new(-50.0, -50.0),
            Vec2::new(50.0, -50.0),
        )),
    ];
    let num_shapes = shapes.len();

    for (i, shape) in shapes.into_iter().enumerate() {
        // Distribute colors evenly across the rainbow.
        let color = Color::hsl(360. * i as f32 / num_shapes as f32, 0.95, 0.7);

        commands.spawn((
            Mesh2d(shape),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(
                // Distribute shapes from -X_EXTENT/2 to +X_EXTENT/2.
                -X_EXTENT / 2. + i as f32 / (num_shapes - 1) as f32 * X_EXTENT,
                0.0,
                0.0,
            ),
            Mass,
            Velocity(Vec2::new(0.0, i as f32 * 10.0)),
        ));
    }

    #[cfg(not(target_arch = "wasm32"))]
    commands.spawn((
        Text::new("Press space to toggle wireframes"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
    ));
}

const GRAVITY: Vec2 = Vec2::new(0.0, -9.81);

fn gravity(mut query: Query<(&mut Transform, &mut Velocity), With<Mass>>, time: Res<Time>) {
    let dt = time.delta_secs();
    for (mut transform, mut velocity) in query.iter_mut() {
        // Runge-Kutta 4 integration
        let pos = Vec2::new(transform.translation.x, transform.translation.y);
        let vel = velocity.0;

        // k1 values
        let k1_vel = GRAVITY;
        let k1_pos = vel;

        // k2 values
        let k2_vel = GRAVITY;
        let k2_pos = vel + k1_vel * dt * 0.5;

        // k3 values
        let k3_vel = GRAVITY;
        let k3_pos = vel + k2_vel * dt * 0.5;

        // k4 values
        let k4_vel = GRAVITY;
        let k4_pos = vel + k3_vel * dt;

        // Final integration
        velocity.0 += (k1_vel + 2.0 * k2_vel + 2.0 * k3_vel + k4_vel) * dt / 6.0;
        let new_pos = pos + (k1_pos + 2.0 * k2_pos + 2.0 * k3_pos + k4_pos) * dt / 6.0;

        transform.translation.x = new_pos.x;
        transform.translation.y = new_pos.y;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn toggle_wireframe(
    mut wireframe_config: ResMut<Wireframe2dConfig>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        wireframe_config.global = !wireframe_config.global;
    }
}

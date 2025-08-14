use bevy::ecs::query::QueryState;
use bevy::prelude::*;
use geometric_algebra_bevy::{graphics::Graphics, systems::*};

fn main() {
    println!("Bevy Geometric Algebra Demo");
    println!("Press ESC to exit");
    println!("Press R to toggle red objects");
    println!("Press G to toggle green objects");
    println!("Press B to toggle blue objects");

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(GA2D)
        .insert_resource(ToggleState::new())
        .add_systems(Startup, setup_system)
        .add_systems(
            Update,
            (
                animate_circles_system,
                calculate_intersections_system,
                update_connecting_lines_system,
            ),
        );
    app.run();
}

fn input(graphics: Res<Graphics>, mut toggle_state: ResMut<ToggleState>) {
    if let Some(keys) = graphics.get_keys() {
        for key in keys {
            match key {
                minifb::Key::R => toggle_state.show_red = !toggle_state.show_red,
                minifb::Key::G => toggle_state.show_green = !toggle_state.show_green,
                minifb::Key::B => toggle_state.show_blue = !toggle_state.show_blue,
                _ => {}
            }
        }
    }
}

struct GA2D;

impl Plugin for GA2D {
    fn build(&self, app: &mut App) {
        let graphics = Graphics::new().expect("Failed to create graphics window");

        app.add_systems(Update, (manual_render_system, input));
        app.insert_resource(graphics);
    }
}

fn manual_render_system(
    mut graphics: ResMut<Graphics>,
    multivector_query: Query<(
        &geometric_algebra_bevy::components::MultiVector,
        &geometric_algebra_bevy::components::GAColor,
        &geometric_algebra_bevy::components::ColorCategory,
        Option<&geometric_algebra_bevy::components::PointSize>,
    )>,
    circle_query: Query<(
        &geometric_algebra_bevy::components::Circle,
        &geometric_algebra_bevy::components::GAColor,
    )>,
    toggle_state: Res<ToggleState>,
) {
    use geometric_algebra_bevy::components::*;
    use geometric_algebra_bevy::ga2::MVec;
    use geometric_algebra_bevy::graphics::colors;
    use geometric_algebra_bevy::multivector::MultiVector as MVTrait;

    // Clear the screen
    graphics.clear(colors::BLACK);

    // Draw coordinate axes
    let x_axis = MVec::line([0.0, 1.0, 0.0]); // Horizontal line through center
    let y_axis = MVec::line([1.0, 0.0, 0.0]); // Vertical line through center
    graphics.draw_line(x_axis, colors::DARK_GRAY);
    graphics.draw_line(y_axis, colors::DARK_GRAY);

    // Query and draw multivectors with color categories
    for (mv, ga_color, category, point_size) in multivector_query.iter() {
        let should_draw = match category {
            ColorCategory::Red => toggle_state.show_red,
            ColorCategory::Green => toggle_state.show_green,
            ColorCategory::Blue => toggle_state.show_blue,
        };

        if should_draw {
            // Try to determine if this is a point or line based on grade
            if let Some(grade) = mv.0.grade() {
                match grade {
                    2 => {
                        // It's a point
                        let size = point_size.map(|ps| ps.0).unwrap_or(6);
                        graphics.draw_point(mv.0, ga_color.0, size);
                    }
                    1 => {
                        // It's a line
                        graphics.draw_line(mv.0, ga_color.0);
                    }
                    _ => {
                        // Default to drawing as a point for other grades
                        let size = point_size.map(|ps| ps.0).unwrap_or(6);
                        graphics.draw_point(mv.0, ga_color.0, size);
                    }
                }
            } else {
                // Mixed grade - default to point
                let size = point_size.map(|ps| ps.0).unwrap_or(6);
                graphics.draw_point(mv.0, ga_color.0, size);
            }
        }
    }

    // Query and draw circles
    for (circle, ga_color) in circle_query.iter() {
        graphics.draw_circle(circle.center.x, circle.center.y, circle.radius, ga_color.0);
    }

    // Update the display
    graphics.update();
}

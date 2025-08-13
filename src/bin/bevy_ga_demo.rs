use bevy::ecs::query::QueryState;
use bevy::prelude::*;
use geometric_algebra_bevy::{components, graphics::Graphics, systems::*};
use minifb::Key;
use std::time::Duration;

fn main() {
    println!("Bevy Geometric Algebra Demo");
    println!("Press ESC to exit");
    println!("Press R to toggle red objects");
    println!("Press G to toggle green objects");
    println!("Press B to toggle blue objects");

    // Create the graphics system on the main thread
    let mut graphics = Graphics::new().expect("Failed to create graphics window");

    // Create Bevy app without running it
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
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

    // Run startup systems
    app.finish();
    app.update();

    // Create query states for rendering
    let mut multivector_query = QueryState::<(
        &components::MultiVector,
        &components::GAColor,
        &components::ColorCategory,
        Option<&components::PointSize>,
    )>::new(app.world_mut());
    let mut circle_query =
        QueryState::<(&components::Circle, &components::GAColor)>::new(app.world_mut());

    // Manual main loop on the main thread
    println!("Starting main loop...");

    while graphics.is_open() && !graphics.is_key_down(Key::Escape) {
        // Handle input manually
        if let Some(keys) = graphics.get_keys() {
            let mut toggle_state = app.world_mut().resource_mut::<ToggleState>();
            for key in keys {
                match key {
                    Key::R => toggle_state.show_red = !toggle_state.show_red,
                    Key::G => toggle_state.show_green = !toggle_state.show_green,
                    Key::B => toggle_state.show_blue = !toggle_state.show_blue,
                    _ => {}
                }
            }
        }

        // Update Bevy systems
        app.update();

        // Manual render system
        manual_render_system(
            &mut graphics,
            &app.world(),
            &mut multivector_query,
            &mut circle_query,
        );

        // Small delay for ~60 FPS
        std::thread::sleep(Duration::from_millis(16));
    }

    println!("Main loop ended.");
}

fn manual_render_system(
    graphics: &mut Graphics,
    world: &World,
    multivector_query: &mut QueryState<(
        &components::MultiVector,
        &components::GAColor,
        &components::ColorCategory,
        Option<&components::PointSize>,
    )>,
    circle_query: &mut QueryState<(&components::Circle, &components::GAColor)>,
) {
    use components::*;
    use geometric_algebra_bevy::ga2::MVec;
    use geometric_algebra_bevy::graphics::colors;
    use geometric_algebra_bevy::multivector::MultiVector as MVTrait;

    let toggle_state = world.resource::<ToggleState>();

    // Clear the screen
    graphics.clear(colors::BLACK);

    // Draw coordinate axes
    let x_axis = MVec::line([0.0, 1.0, 0.0]); // Horizontal line through center
    let y_axis = MVec::line([1.0, 0.0, 0.0]); // Vertical line through center
    graphics.draw_line(x_axis, colors::DARK_GRAY);
    graphics.draw_line(y_axis, colors::DARK_GRAY);

    // Query and draw multivectors with color categories
    for (mv, ga_color, category, point_size) in multivector_query.iter(world) {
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
    for (circle, ga_color) in circle_query.iter(world) {
        graphics.draw_circle(circle.center.x, circle.center.y, circle.radius, ga_color.0);
    }

    // Update the display
    graphics.update();
}

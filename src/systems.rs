use crate::components::{self, *};
use crate::ga2::MVec;
use crate::graphics::{Graphics, colors};
use crate::multivector::MultiVector as MVTrait;
use bevy::prelude::*;
use minifb::Key;

/// Resource for tracking toggle states
#[derive(Resource, Default)]
pub struct ToggleState {
    pub show_red: bool,
    pub show_green: bool,
    pub show_blue: bool,
}

impl ToggleState {
    pub fn new() -> Self {
        Self {
            show_red: true,
            show_green: true,
            show_blue: true,
        }
    }
}

/// System to handle keyboard input for color toggles
pub fn handle_input_system(mut graphics: ResMut<Graphics>, mut toggle_state: ResMut<ToggleState>) {
    if let Some(keys) = graphics.get_keys() {
        for key in keys {
            match key {
                Key::R => toggle_state.show_red = !toggle_state.show_red,
                Key::G => toggle_state.show_green = !toggle_state.show_green,
                Key::B => toggle_state.show_blue = !toggle_state.show_blue,
                _ => {}
            }
        }
    }
}

/// System to animate circles in circular patterns
pub fn animate_circles_system(
    time: Res<Time>,
    mut circle_query: Query<(&mut components::Circle, &AnimatedCircle)>,
) {
    for (mut circle, animated) in circle_query.iter_mut() {
        let elapsed = time.elapsed_secs() * animated.speed;
        circle.center.x = animated.radius * elapsed.cos();
        circle.center.y = animated.radius * elapsed.sin();
    }
}

/// System to calculate intersections between lines
pub fn calculate_intersections_system(
    mut commands: Commands,
    line_query: Query<(Entity, &MultiVector), (With<ColorCategory>, Without<Intersection>)>,
    intersection_query: Query<Entity, With<Intersection>>,
) {
    // Clean up old intersections
    for entity in intersection_query.iter() {
        commands.entity(entity).despawn();
    }

    // Find all lines and calculate their intersections
    let lines: Vec<_> = line_query.iter().collect();

    for (i, (entity_a, mv_a)) in lines.iter().enumerate() {
        for (entity_b, mv_b) in lines.iter().skip(i + 1) {
            // Calculate intersection using GA meet operation
            let intersection = (mv_a.0 * mv_b.0 - mv_b.0 * mv_a.0) * 0.5;

            // Check if we got a valid point (grade 2 multivector representing a point)
            if let Some(grade) = intersection.grade() {
                if grade == 2 {
                    commands.spawn((
                        MultiVector(intersection),
                        GAColor::CYAN,
                        Visible,
                        PointSize::default(),
                        Intersection {
                            source_a: *entity_a,
                            source_b: *entity_b,
                        },
                        ColorCategory::Blue,
                    ));
                }
            }
        }
    }
}

/// System to create connecting lines between points
pub fn update_connecting_lines_system(
    mut commands: Commands,
    time: Res<Time>,
    point_query: Query<(Entity, &MultiVector), (With<ColorCategory>, Without<Intersection>)>,
    connecting_line_query: Query<Entity, With<ConnectingLine>>,
) {
    // Only show connecting lines every 2 seconds (toggle effect)
    let show_lines = (time.elapsed_secs() % 4.0) < 2.0;

    // Clean up old connecting lines
    for entity in connecting_line_query.iter() {
        commands.entity(entity).despawn();
    }

    if show_lines {
        let points: Vec<_> = point_query.iter().collect();

        // Create lines between first two points if they exist
        if points.len() >= 2 {
            let (entity_a, mv_a) = points[0];
            let (entity_b, mv_b) = points[1];

            // Create connecting line using dual operation
            let connecting_line =
                (mv_a.0.dual() * mv_b.0.dual() - mv_b.0.dual() * mv_a.0.dual()) * 0.5;

            if let Some(grade) = connecting_line.grade() {
                if grade == 1 {
                    commands.spawn((
                        MultiVector(connecting_line),
                        GAColor::MAGENTA,
                        Visible,
                        ConnectingLine {
                            point_a: entity_a,
                            point_b: entity_b,
                        },
                    ));
                }
            }
        }
    }
}

/// Main rendering system that extracts ECS data and renders using our Graphics struct
pub fn render_system(
    mut graphics: ResMut<Graphics>,
    toggle_state: Res<ToggleState>,
    multivector_query: Query<(&MultiVector, &GAColor, &PointSize), With<Visible>>,
    circle_query: Query<(&components::Circle, &GAColor), With<Visible>>,
    colored_mv_query: Query<
        (&MultiVector, &GAColor, &ColorCategory, Option<&PointSize>),
        With<Visible>,
    >,
) {
    // Clear the screen
    graphics.clear(colors::BLACK);

    // Draw coordinate axes
    let x_axis = MVec::line([0.0, 1.0, 0.0]); // Horizontal line through center
    let y_axis = MVec::line([1.0, 0.0, 0.0]); // Vertical line through center
    graphics.draw_line(x_axis, colors::DARK_GRAY);
    graphics.draw_line(y_axis, colors::DARK_GRAY);

    // Draw multivectors with color categories (respecting toggles)
    for (mv, ga_color, category, point_size) in colored_mv_query.iter() {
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

    // Draw regular multivectors (without color categories)
    for (mv, ga_color, point_size) in multivector_query.iter() {
        // Skip if this entity also has a ColorCategory (already handled above)
        if let Some(grade) = mv.0.grade() {
            match grade {
                2 => graphics.draw_point(mv.0, ga_color.0, point_size.0),
                1 => graphics.draw_line(mv.0, ga_color.0),
                _ => graphics.draw_point(mv.0, ga_color.0, point_size.0),
            }
        } else {
            graphics.draw_point(mv.0, ga_color.0, point_size.0);
        }
    }

    // Draw circles
    for (circle, ga_color) in circle_query.iter() {
        graphics.draw_circle(circle.center.x, circle.center.y, circle.radius, ga_color.0);
    }

    // Update the display
    graphics.update();
}

/// System to check if the window should close
pub fn window_close_system(graphics: Res<Graphics>, mut exit: EventWriter<AppExit>) {
    if !graphics.is_open() || graphics.is_key_down(Key::Escape) {
        exit.send(AppExit::Success);
    }
}

/// Setup system to create initial entities
pub fn setup_system(mut commands: Commands) {
    // Create some geometric algebra objects to visualize
    commands.spawn((
        MultiVector::point([0.5, 0.3]),
        GAColor::RED,
        ColorCategory::Red,
        PointSize(8),
        Visible,
    ));

    commands.spawn((
        MultiVector::point([-0.5, -0.3]),
        GAColor::GREEN,
        ColorCategory::Green,
        PointSize(8),
        Visible,
    ));

    commands.spawn((
        MultiVector::point([0.2, -0.5]),
        GAColor::BLUE,
        ColorCategory::Blue,
        PointSize(8),
        Visible,
    ));

    // Create some lines
    commands.spawn((
        MultiVector::line([1.0, 0.5, 0.2]),
        GAColor::RED,
        ColorCategory::Red,
        Visible,
    ));

    commands.spawn((
        MultiVector::line([-0.5, 1.0, -0.1]),
        GAColor::GREEN,
        ColorCategory::Green,
        Visible,
    ));

    // Create an animated circle
    commands.spawn((
        components::Circle::new(Vec2::ZERO, 0.1),
        AnimatedCircle::new(0.05, 0.6), // slow speed, large orbit
        GAColor::YELLOW,
        Visible,
    ));
}

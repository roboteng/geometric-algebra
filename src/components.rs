use crate::ga2::MVec;
use bevy::prelude::*;

/// Wrapper component around MVec for use in Bevy ECS
#[derive(Component, Clone, Copy, Debug)]
pub struct MultiVector(pub MVec);

impl MultiVector {
    pub fn point(coords: [f32; 2]) -> Self {
        Self(MVec::point(coords))
    }

    pub fn line(coeffs: [f32; 3]) -> Self {
        Self(MVec::line(coeffs))
    }

    pub fn scalar(value: f32) -> Self {
        Self(MVec::scalar(value))
    }

    pub fn pseudoscalar(value: f32) -> Self {
        Self(MVec::pseudoscalar(value))
    }
}

/// Circle component for circular objects
#[derive(Component, Clone, Copy, Debug)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: Vec2, radius: f32) -> Self {
        Self { center, radius }
    }
}

/// Color component for rendering GA objects
#[derive(Component, Clone, Copy, Debug)]
pub struct GAColor(pub u32);

impl GAColor {
    pub const BLACK: Self = Self(0x000000);
    pub const WHITE: Self = Self(0xFFFFFF);
    pub const RED: Self = Self(0xFF0000);
    pub const GREEN: Self = Self(0x00FF00);
    pub const BLUE: Self = Self(0x0000FF);
    pub const YELLOW: Self = Self(0xFFFF00);
    pub const CYAN: Self = Self(0x00FFFF);
    pub const MAGENTA: Self = Self(0xFF00FF);
    pub const GRAY: Self = Self(0x808080);
    pub const DARK_GRAY: Self = Self(0x404040);
}

/// Marker component for objects that should be visible
#[derive(Component, Clone, Copy, Debug)]
pub struct Visible;

/// Component for circles that animate in circular patterns
#[derive(Component, Clone, Copy, Debug)]
pub struct AnimatedCircle {
    pub speed: f32,
    pub radius: f32, // Orbit radius
}

impl AnimatedCircle {
    pub fn new(speed: f32, radius: f32) -> Self {
        Self { speed, radius }
    }
}

/// Component to toggle visibility based on color category
#[derive(Component, Clone, Copy, Debug)]
pub enum ColorCategory {
    Red,
    Green,
    Blue,
}

/// Component for storing the size of points when rendered
#[derive(Component, Clone, Copy, Debug)]
pub struct PointSize(pub usize);

impl Default for PointSize {
    fn default() -> Self {
        Self(6)
    }
}

/// Component that marks an entity as a computed intersection
/// This helps identify dynamically calculated objects
#[derive(Component, Clone, Copy, Debug)]
pub struct Intersection {
    pub source_a: Entity,
    pub source_b: Entity,
}

/// Component for lines that connect two points
#[derive(Component, Clone, Copy, Debug)]
pub struct ConnectingLine {
    pub point_a: Entity,
    pub point_b: Entity,
}

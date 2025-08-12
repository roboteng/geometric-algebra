use crate::ga2::{MVec, MultiVector};
use bevy::prelude::*;

impl From<Transform> for MVec<MultiVector> {
    fn from(transform: Transform) -> Self {
        let translation = transform.translation;
        let scale_factor = transform.scale.x;

        let mut items = [0.0; 8];

        // 2D rotor form: cos(θ/2) + sin(θ/2)·e12
        // Direct quaternion mapping: quaternion w,z -> rotor scalar, e12
        items[crate::ga2::e] = transform.rotation.w;
        items[crate::ga2::e0] = scale_factor;
        items[crate::ga2::e01] = translation.x;
        items[crate::ga2::e20] = translation.y;
        items[crate::ga2::e12] = transform.rotation.z;

        MVec::new(items)
    }
}

impl From<MVec<MultiVector>> for Transform {
    fn from(mvec: MVec<MultiVector>) -> Self {
        let scale_factor = mvec.items[crate::ga2::e0];

        let translation = Vec3::new(
            mvec.items[crate::ga2::e01],
            mvec.items[crate::ga2::e20],
            0.0,
        );

        // Extract rotor components: cos(θ/2) + sin(θ/2)·e12
        let cos_half_angle = mvec.items[crate::ga2::e];
        let sin_half_angle = mvec.items[crate::ga2::e12];

        // Convert back to quaternion (which also uses half-angle encoding)
        let rotation = Quat::from_xyzw(0.0, 0.0, sin_half_angle, cos_half_angle);

        let scale = Vec3::splat(scale_factor.abs());

        Transform {
            translation,
            rotation,
            scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::{Quat, Vec3};
    use std::f32::consts::PI;

    #[test]
    fn diagnostic_precision_issues() {
        // Test case 5 that was failing - small rotation
        let original = Transform {
            translation: Vec3::new(0.001, -0.002, 0.0),
            rotation: Quat::from_rotation_z(0.01),
            scale: Vec3::splat(0.1),
        };

        println!("=== DIAGNOSTIC FOR SMALL ROTATION CASE ===");
        println!("Original transform: {:?}", original);

        // Issue 1: Check Euler conversion precision
        let euler_angle = original.rotation.to_euler(bevy::math::EulerRot::ZYX).0;
        let reconstructed_quat = Quat::from_rotation_z(euler_angle);
        println!("Original quat: {:?}", original.rotation);
        println!("Euler angle: {}", euler_angle);
        println!("Reconstructed quat: {:?}", reconstructed_quat);
        println!(
            "Euler roundtrip angle diff: {}",
            original.rotation.angle_between(reconstructed_quat)
        );

        // Issue 2: Check scale factor effects
        let mvec: MVec<MultiVector> = original.into();
        println!("MVec items: {:?}", mvec.items);
        println!("Scale factor in mvec[e]: {}", mvec.items[crate::ga2::e]);

        // Issue 3: Check quaternion normalization
        println!("Original quat length: {}", original.rotation.length());
        println!("Reconstructed quat length: {}", reconstructed_quat.length());

        // Issue 4: Check f32 precision limits
        println!("Original angle as f32: {}", 0.01f32);
        println!("Euler angle as f32: {}", euler_angle);

        let roundtrip: Transform = mvec.into();
        println!("Final roundtrip transform: {:?}", roundtrip);

        // Issue 5: Check both quaternion representations
        let neg_quat = -reconstructed_quat;
        println!("Negative quat: {:?}", neg_quat);
        println!(
            "Angle between original and negative: {}",
            original.rotation.angle_between(neg_quat)
        );
    }

    #[test]
    fn transform_roundtrip_table_driven() {
        let test_cases = [
            // Basic case
            Transform {
                translation: Vec3::new(10.0, 20.0, 0.0),
                rotation: Quat::from_rotation_z(1.5),
                scale: Vec3::splat(2.0),
            },
            // Identity transform
            Transform::IDENTITY,
            // Zero translation
            Transform {
                translation: Vec3::ZERO,
                rotation: Quat::from_rotation_z(PI / 4.0),
                scale: Vec3::splat(1.5),
            },
            // No rotation
            Transform {
                translation: Vec3::new(-5.0, 15.0, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::splat(0.5),
            },
            // Large values
            Transform {
                translation: Vec3::new(1000.0, -2000.0, 0.0),
                rotation: Quat::from_rotation_z(2.0 * PI),
                scale: Vec3::splat(10.0),
            },
            // Small values
            Transform {
                translation: Vec3::new(0.001, -0.002, 0.0),
                rotation: Quat::from_rotation_z(0.01),
                scale: Vec3::splat(0.1),
            },
            // Negative rotation
            Transform {
                translation: Vec3::new(7.0, -3.0, 0.0),
                rotation: Quat::from_rotation_z(-PI / 3.0),
                scale: Vec3::splat(3.0),
            },
        ];

        for (i, original) in test_cases.iter().enumerate() {
            let mvec: MVec<MultiVector> = (*original).into();
            let roundtrip: Transform = mvec.into();

            assert!(
                (original.translation.x - roundtrip.translation.x).abs() < 1e-5,
                "Case {}: translation.x mismatch {} vs {}",
                i,
                original.translation.x,
                roundtrip.translation.x
            );
            assert!(
                (original.translation.y - roundtrip.translation.y).abs() < 1e-5,
                "Case {}: translation.y mismatch {} vs {}",
                i,
                original.translation.y,
                roundtrip.translation.y
            );
            assert!(
                (original.translation.z - roundtrip.translation.z).abs() < 1e-5,
                "Case {}: translation.z mismatch {} vs {}",
                i,
                original.translation.z,
                roundtrip.translation.z
            );

            let angle_diff = (original.rotation.angle_between(roundtrip.rotation)).abs();
            assert!(
                angle_diff < 1e-3,
                "Case {}: rotation angle difference {} (original: {:?}, roundtrip: {:?})",
                i,
                angle_diff,
                original.rotation,
                roundtrip.rotation
            );

            assert!(
                (original.scale.x - roundtrip.scale.x).abs() < 1e-5,
                "Case {}: scale.x mismatch {} vs {}",
                i,
                original.scale.x,
                roundtrip.scale.x
            );
        }
    }

    #[test]
    fn test_90_degree_rotation_equivalence() {
        use std::f32::consts::PI;

        // Create a 90-degree rotation using Transform
        let transform_90 = Transform {
            translation: Vec3::ZERO,
            rotation: Quat::from_rotation_z(PI / 2.0),
            scale: Vec3::ONE,
        };

        // Convert to multivector
        let mvec_90: MVec<MultiVector> = transform_90.into();

        // Create a 90-degree rotor directly: cos(45°) + sin(45°)·e12
        let rotor_90 = {
            let mut items = [0.0; 8];
            items[crate::ga2::e] = (PI / 4.0).cos(); // cos(π/4) ≈ 0.707
            items[crate::ga2::e12] = (PI / 4.0).sin(); // sin(π/4) ≈ 0.707
            MVec::new(items)
        };

        // Both should represent the same 90-degree rotation
        assert!(
            (mvec_90.items[crate::ga2::e] - rotor_90.items[crate::ga2::e]).abs() < 1e-6,
            "Scalar components should match: {} vs {}",
            mvec_90.items[crate::ga2::e],
            rotor_90.items[crate::ga2::e]
        );
        assert!(
            (mvec_90.items[crate::ga2::e12] - rotor_90.items[crate::ga2::e12]).abs() < 1e-6,
            "e12 components should match: {} vs {}",
            mvec_90.items[crate::ga2::e12],
            rotor_90.items[crate::ga2::e12]
        );

        // Test that both convert back to the same Transform
        let back_to_transform: Transform = mvec_90.into();
        let rotor_to_transform: Transform = rotor_90.into();

        let angle_diff = transform_90
            .rotation
            .angle_between(back_to_transform.rotation)
            .abs();
        assert!(
            angle_diff < 1e-3,
            "Transform roundtrip should preserve rotation"
        );

        let rotor_angle_diff = transform_90
            .rotation
            .angle_between(rotor_to_transform.rotation)
            .abs();
        assert!(
            rotor_angle_diff < 1e-3,
            "Direct rotor should convert to same Transform"
        );
    }

    #[test]
    fn test_bivector_rotation_operations() {
        // Test that e12 bivector acts as rotation generator
        let e12_unit = MVec::<MultiVector>::e12();

        // Test that multiplying by e12 rotates vectors by 90 degrees
        let e1_unit = MVec::<MultiVector>::e1();
        let e2_unit = MVec::<MultiVector>::e2();

        // e1 * e12 should give e2 (rotated 90 degrees)
        let rotated_e1 = e1_unit * e12_unit;
        println!("e1 * e12 = {:?}", rotated_e1.items);
        println!("e2 = {:?}", e2_unit.items);

        // e2 * e12 should give -e1 (rotated 90 degrees)
        let rotated_e2 = e2_unit * e12_unit;
        let neg_e1 = MVec::<MultiVector>::e1() * -1.0;
        println!("e2 * e12 = {:?}", rotated_e2.items);
        println!("-e1 = {:?}", neg_e1.items);

        // Verify the 90-degree rotation property
        assert!((rotated_e1.items[crate::ga2::e2] - e2_unit.items[crate::ga2::e2]).abs() < 1e-6);
        assert!((rotated_e2.items[crate::ga2::e1] - neg_e1.items[crate::ga2::e1]).abs() < 1e-6);
    }

    #[test]
    fn test_rotation_angles_equivalence() {
        use std::f32::consts::PI;

        let test_angles = [0.0, PI / 6.0, PI / 4.0, PI / 3.0, PI / 2.0, PI, -PI / 4.0];

        for angle in test_angles {
            // Create rotation using Transform
            let transform = Transform {
                translation: Vec3::ZERO,
                rotation: Quat::from_rotation_z(angle),
                scale: Vec3::ONE,
            };

            // Convert to multivector
            let mvec: MVec<MultiVector> = transform.into();

            // Create rotor directly: cos(θ/2) + sin(θ/2)·e12
            let rotor = {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = (angle / 2.0).cos();
                items[crate::ga2::e12] = (angle / 2.0).sin();
                MVec::new(items)
            };

            // They should be equivalent
            assert!(
                (mvec.items[crate::ga2::e] - rotor.items[crate::ga2::e]).abs() < 1e-6,
                "Scalar mismatch for angle {}: {} vs {}",
                angle,
                mvec.items[crate::ga2::e],
                rotor.items[crate::ga2::e]
            );
            assert!(
                (mvec.items[crate::ga2::e12] - rotor.items[crate::ga2::e12]).abs() < 1e-6,
                "e12 mismatch for angle {}: {} vs {}",
                angle,
                mvec.items[crate::ga2::e12],
                rotor.items[crate::ga2::e12]
            );
        }
    }

    #[test]
    fn mvec_roundtrip_table_driven() {
        let test_cases = [
            // Basic multivector
            {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = 2.0;
                items[crate::ga2::e01] = 15.0;
                items[crate::ga2::e20] = 25.0;
                items[crate::ga2::e12] = 0.5;
                items
            },
            // Identity-like
            {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = 1.0;
                items
            },
            // Only translation
            {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = 1.0;
                items[crate::ga2::e01] = 10.0;
                items[crate::ga2::e20] = -5.0;
                items
            },
            // Only rotation
            {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = 1.0;
                items[crate::ga2::e12] = PI / 6.0;
                items
            },
            // Large scale
            {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = 10.0;
                items[crate::ga2::e01] = 100.0;
                items[crate::ga2::e20] = -200.0;
                items[crate::ga2::e12] = 5.0;
                items
            },
            // Small scale
            {
                let mut items = [0.0; 8];
                items[crate::ga2::e] = 0.1;
                items[crate::ga2::e01] = 0.01;
                items[crate::ga2::e20] = -0.02;
                items[crate::ga2::e12] = 0.05;
                items
            },
        ];

        for (i, test_items) in test_cases.iter().enumerate() {
            let original = MVec::new(*test_items);
            let transform: Transform = original.into();
            let roundtrip: MVec<MultiVector> = transform.into();

            for j in 0..8 {
                assert!(
                    (original.items[j] - roundtrip.items[j]).abs() < 1e-5,
                    "Case {}: mismatch at index {}: {} vs {}",
                    i,
                    j,
                    original.items[j],
                    roundtrip.items[j]
                );
            }
        }
    }
}

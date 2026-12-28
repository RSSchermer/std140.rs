use std::mem::{offset_of, size_of};

// Regression test for https://github.com/RSSchermer/std140.rs/issues/5
// In std140, a vec3 occupies 12 bytes (base alignment 16, but the next
// scalar member packs into the trailing 4 bytes). `#[repr(C, align(16))]`
// on vec3 rounded its size up to 16, shifting every following field by 4.

#[std140::repr_std140]
struct PushConstants {
    transformation_matrix: std140::mat4x4,
    camera_pos: std140::vec3,
    chunk_count: std140::uint,
    chunk_size: std140::float,
}

#[test]
fn vec3_followed_by_scalars_packs_into_padding() {
    assert_eq!(offset_of!(PushConstants, transformation_matrix), 0);
    assert_eq!(offset_of!(PushConstants, camera_pos), 64);
    assert_eq!(offset_of!(PushConstants, chunk_count), 76);
    assert_eq!(offset_of!(PushConstants, chunk_size), 80);
    assert_eq!(size_of::<PushConstants>(), 96);
}

#[test]
fn vec3_types_have_std140_size() {
    assert_eq!(size_of::<std140::vec3>(), 12);
    assert_eq!(size_of::<std140::ivec3>(), 12);
    assert_eq!(size_of::<std140::uvec3>(), 12);
    assert_eq!(size_of::<std140::bvec3>(), 12);
    assert_eq!(size_of::<std140::dvec3>(), 24);
}

#[test]
fn vec3_at_start_followed_by_scalar() {
    #[std140::repr_std140]
    struct Vec3ThenFloat {
        position: std140::vec3,
        intensity: std140::float,
    }

    assert_eq!(offset_of!(Vec3ThenFloat, position), 0);
    assert_eq!(offset_of!(Vec3ThenFloat, intensity), 12);
}

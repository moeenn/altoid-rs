use raylib::ffi::Vector2;

pub fn rotate_point(point: Vector2, center: Vector2, angle_deg: f32) -> Vector2 {
    let angle_rad = angle_deg.to_radians();
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();

    let dist_x = point.x - center.x;
    let dist_y = point.y - center.y;

    Vector2 {
        x: center.x + (dist_x * cos_a - dist_y * sin_a),
        y: center.y + (dist_x * sin_a + dist_y * cos_a),
    }
}

pub fn angle_in_degrees(from: &Vector2, towards: &Vector2) -> f32 {
    let dist_x = towards.x - from.x;
    let dist_y = towards.y - from.y;
    let angle_rad = dist_y.atan2(dist_x);
    let angle_deg = angle_rad.to_degrees();

    const ANGLE_ADJ: f32 = 90.0;
    angle_deg + ANGLE_ADJ
}

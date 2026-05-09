use blue_engine::*;
use std::f32::consts::FRAC_PI_2;
use std::time::Instant;

const FACE_U: usize = 0;
const FACE_R: usize = 1;
const FACE_F: usize = 2;
const FACE_D: usize = 3;
const FACE_L: usize = 4;
const FACE_B: usize = 5;

const FACE_COLORS: [[f32; 4]; 6] = [
    [1.0, 1.0, 1.0, 1.0], // U: White
    [0.8, 0.0, 0.0, 1.0], // R: Red
    [0.0, 0.7, 0.0, 1.0], // F: Green
    [1.0, 0.9, 0.0, 1.0], // D: Yellow
    [1.0, 0.5, 0.0, 1.0], // L: Orange
    [0.0, 0.0, 0.8, 1.0], // B: Blue
];

const CUBIE_SPACING: f32 = 1.05;
const CUBIE_SCALE: f32 = 0.47;
const STICKER_SCALE: f32 = 0.42;
const STICKER_THICKNESS: f32 = 0.1;
const STICKER_OFFSET: f32 = 0.5;
const ANIM_DURATION: f32 = 0.3;

type Cycle4 = [usize; 4];

const MOVES: [[Cycle4; 5]; 6] = [
    // U CW
    [
        [0, 2, 8, 6],     // U face corners (top-left → top-right → bot-right → bot-left)
        [1, 5, 7, 3],     // U face edges   (top → right → bot → left)
        [18, 9, 45, 36],  // adjacent row 1: F[0] → R[0] → B[0] → L[0]
        [19, 10, 46, 37], // adjacent row 2
        [20, 11, 47, 38], // adjacent row 3
    ],
    // R CW
    [
        [9, 11, 17, 15],
        [10, 14, 16, 12],
        [20, 2, 51, 29],
        [23, 5, 48, 32],
        [26, 8, 45, 35],
    ],
    // F CW
    [
        [18, 20, 26, 24],
        [19, 23, 25, 21],
        [9, 6, 44, 29],
        [12, 7, 41, 28],
        [15, 8, 38, 27],
    ],
    // D CW
    [
        [27, 29, 35, 33],
        [28, 32, 34, 30],
        [24, 42, 51, 15],
        [25, 43, 52, 16],
        [26, 44, 53, 17],
    ],
    // L CW
    [
        [36, 38, 44, 42],
        [37, 41, 43, 39],
        [18, 0, 53, 27],
        [21, 3, 50, 30],
        [24, 6, 47, 33],
    ],
    // B CW
    [
        [45, 47, 53, 51],
        [46, 50, 52, 48],
        [0, 11, 35, 42],
        [1, 14, 34, 39],
        [2, 17, 33, 36],
    ],
];

// (rotation_axis, angle_for_cw): axis 0=X, 1=Y, 2=Z
const FACE_ANIM: [(usize, f32); 6] = [
    (1, FRAC_PI_2),  // U CW: Y +90°
    (0, -FRAC_PI_2), // R CW: X -90°
    (2, FRAC_PI_2),  // F CW: Z +90°
    (1, -FRAC_PI_2), // D CW: Y -90°
    (0, FRAC_PI_2),  // L CW: X +90°
    (2, -FRAC_PI_2), // B CW: Z -90°
];

// (layer_axis, layer_value)
const FACE_LAYER: [(usize, i32); 6] = [
    (1, 1),  // U: y=1
    (0, 1),  // R: x=1
    (2, 1),  // F: z=1
    (1, -1), // D: y=-1
    (0, -1), // L: x=-1
    (2, -1), // B: z=-1
];

struct Animation {
    sticker_indices: Vec<usize>,
    sticker_base_pos: Vec<[f32; 3]>,
    cubie_names: Vec<String>,
    cubie_base_pos: Vec<[f32; 3]>,
    axis: usize,
    total_angle: f32,
    start: Instant,
    face: usize,
    clockwise: bool,
}

fn apply_cycle_cw(s: &mut [usize; 54], c: &Cycle4) {
    let tmp = s[c[3]];
    s[c[3]] = s[c[2]];
    s[c[2]] = s[c[1]];
    s[c[1]] = s[c[0]];
    s[c[0]] = tmp;
}

fn apply_cycle_ccw(s: &mut [usize; 54], c: &Cycle4) {
    let tmp = s[c[0]];
    s[c[0]] = s[c[1]];
    s[c[1]] = s[c[2]];
    s[c[2]] = s[c[3]];
    s[c[3]] = tmp;
}

fn apply_move(stickers: &mut [usize; 54], face: usize, clockwise: bool) {
    for cycle in &MOVES[face] {
        if clockwise {
            apply_cycle_cw(stickers, cycle);
        } else {
            apply_cycle_ccw(stickers, cycle);
        }
    }
}

fn sticker_name(idx: usize) -> String {
    format!("sticker_{idx}")
}

fn sticker_world_pos(cubie: [i32; 3], normal: [i32; 3]) -> [f32; 3] {
    [
        cubie[0] as f32 * CUBIE_SPACING + normal[0] as f32 * STICKER_OFFSET,
        cubie[1] as f32 * CUBIE_SPACING + normal[1] as f32 * STICKER_OFFSET,
        cubie[2] as f32 * CUBIE_SPACING + normal[2] as f32 * STICKER_OFFSET,
    ]
}

fn sticker_scale(normal: [i32; 3]) -> [f32; 3] {
    if normal[0] != 0 {
        [STICKER_THICKNESS, STICKER_SCALE, STICKER_SCALE]
    } else if normal[1] != 0 {
        [STICKER_SCALE, STICKER_THICKNESS, STICKER_SCALE]
    } else {
        [STICKER_SCALE, STICKER_SCALE, STICKER_THICKNESS]
    }
}

fn compute_sticker_data() -> [([i32; 3], [i32; 3]); 54] {
    let mut data = [([0i32; 3], [0i32; 3]); 54];
    for i in 0..9 {
        let (row, col) = (i / 3, i % 3);
        data[i] = ([col as i32 - 1, 1, row as i32 - 1], [0, 1, 0]);
        data[9 + i] = ([1, 1 - row as i32, 1 - col as i32], [1, 0, 0]);
        data[18 + i] = ([col as i32 - 1, 1 - row as i32, 1], [0, 0, 1]);
        data[27 + i] = ([col as i32 - 1, -1, 1 - row as i32], [0, -1, 0]);
        data[36 + i] = ([-1, 1 - row as i32, col as i32 - 1], [-1, 0, 0]);
        data[45 + i] = ([1 - col as i32, 1 - row as i32, -1], [0, 0, -1]);
    }
    data
}

// Rotate a point around the given axis (0=X,1=Y,2=Z) by theta radians
fn rotate_around_axis(p: [f32; 3], axis: usize, theta: f32) -> [f32; 3] {
    let (s, c) = theta.sin_cos();
    match axis {
        0 => [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]],
        1 => [c * p[0] + s * p[2], p[1], -s * p[0] + c * p[2]],
        _ => [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]],
    }
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new()?;

    let sticker_data = compute_sticker_data();

    // Create cubie bodies (26 dark gray cubes)
    for x in -1..=1i32 {
        for y in -1..=1i32 {
            for z in -1..=1i32 {
                if x == 0 && y == 0 && z == 0 {
                    continue;
                }
                let name = format!("cubie_{}_{}_{}", x + 1, y + 1, z + 1);
                primitive_shapes::cube(
                    &name,
                    ObjectSettings::default(),
                    &mut engine.renderer,
                    &mut engine.objects,
                )?;
                let obj = engine.objects.get_mut(name.as_str()).unwrap();
                obj.set_position([
                    x as f32 * CUBIE_SPACING,
                    y as f32 * CUBIE_SPACING,
                    z as f32 * CUBIE_SPACING,
                ]);
                obj.set_scale([CUBIE_SCALE, CUBIE_SCALE, CUBIE_SCALE]);
                obj.set_color(0.15, 0.15, 0.15, 1.0);
            }
        }
    }

    // Create sticker objects (54 thin colored slabs)
    for (idx, (cubie, normal)) in sticker_data.iter().enumerate() {
        let name = sticker_name(idx);
        let face = idx / 9;
        let color = FACE_COLORS[face];
        primitive_shapes::cube(
            &name,
            ObjectSettings::default(),
            &mut engine.renderer,
            &mut engine.objects,
        )?;
        let obj = engine.objects.get_mut(name.as_str()).unwrap();
        obj.set_position(sticker_world_pos(*cubie, *normal));
        obj.set_scale(sticker_scale(*normal));
        obj.set_color(color[0], color[1], color[2], color[3]);
    }

    let mut cube_state = [0usize; 54];
    for face in 0..6 {
        for i in 0..9 {
            cube_state[face * 9 + i] = face;
        }
    }

    let mut theta: f32 = 0.6;
    let mut phi: f32 = 0.4;
    let camera_dist: f32 = 7.0;
    let mut animation: Option<Animation> = None;
    let mut fps_last = Instant::now();
    let mut fps_frames: u32 = 0;
    let mut last_cursor: Option<(f32, f32)> = None;

    engine.update_loop(move |engine| {
        // --- FPS counter (printed every second) ---
        fps_frames += 1;
        let fps_elapsed = fps_last.elapsed().as_secs_f32();
        if fps_elapsed >= 1.0 {
            println!("FPS: {:.0}", fps_frames as f32 / fps_elapsed);
            fps_frames = 0;
            fps_last = Instant::now();
        }

        // --- Camera orbit ---
        let left = engine.simple_input.key_held(KeyCode::ArrowLeft);
        let right = engine.simple_input.key_held(KeyCode::ArrowRight);
        let up = engine.simple_input.key_held(KeyCode::ArrowUp);
        let down = engine.simple_input.key_held(KeyCode::ArrowDown);

        if left {
            theta -= 0.03;
        }
        if right {
            theta += 0.03;
        }
        if up {
            phi += 0.03;
        }
        if down {
            phi -= 0.03;
        }

        if engine.simple_input.mouse_held(MouseButton::Left) {
            if let Some((cx, cy)) = engine.simple_input.cursor() {
                if let Some((lx, ly)) = last_cursor {
                    theta += (cx - lx) * 0.005;
                    phi -= (cy - ly) * 0.005;
                }
                last_cursor = Some((cx, cy));
            }
        } else {
            last_cursor = None;
        }

        phi = phi.clamp(-1.4, 1.4);

        let cam_x = camera_dist * theta.sin() * phi.cos();
        let cam_y = camera_dist * phi.sin();
        let cam_z = camera_dist * theta.cos() * phi.cos();
        engine.camera.set_position([cam_x, cam_y, cam_z]);
        engine.camera.set_target([0.0, 0.0, 0.0]);

        // --- Animate active turn ---
        let mut anim_done = false;
        if let Some(ref anim) = animation {
            let t = (anim.start.elapsed().as_secs_f32() / ANIM_DURATION).min(1.0);
            let angle = anim.total_angle * smoothstep(t);

            let mut euler = [0f32; 3];
            euler[anim.axis] = angle;

            for (i, &idx) in anim.sticker_indices.iter().enumerate() {
                let new_pos = rotate_around_axis(anim.sticker_base_pos[i], anim.axis, angle);
                let name = sticker_name(idx);
                if let Some(obj) = engine.objects.get_mut(name.as_str()) {
                    obj.set_position(new_pos);
                    obj.set_rotation(euler);
                }
            }

            for (i, name) in anim.cubie_names.iter().enumerate() {
                let new_pos = rotate_around_axis(anim.cubie_base_pos[i], anim.axis, angle);
                if let Some(obj) = engine.objects.get_mut(name.as_str()) {
                    obj.set_position(new_pos);
                    obj.set_rotation(euler);
                }
            }

            anim_done = t >= 1.0;
        }

        if anim_done {
            let anim = animation.take().unwrap();

            // Reset all animated objects to canonical state
            for &idx in &anim.sticker_indices {
                let (cubie, normal) = sticker_data[idx];
                let name = sticker_name(idx);
                if let Some(obj) = engine.objects.get_mut(name.as_str()) {
                    obj.set_position(sticker_world_pos(cubie, normal));
                    obj.set_rotation([0.0f32, 0.0, 0.0]);
                }
            }
            for (i, name) in anim.cubie_names.iter().enumerate() {
                if let Some(obj) = engine.objects.get_mut(name.as_str()) {
                    obj.set_position(anim.cubie_base_pos[i]);
                    obj.set_rotation([0.0f32, 0.0, 0.0]);
                }
            }

            // Apply logical state change
            apply_move(&mut cube_state, anim.face, anim.clockwise);

            // Refresh all sticker colors
            for idx in 0..54 {
                let color = FACE_COLORS[cube_state[idx]];
                let name = sticker_name(idx);
                if let Some(obj) = engine.objects.get_mut(name.as_str()) {
                    obj.set_color(color[0], color[1], color[2], color[3]);
                }
            }
        }

        // --- Queue new move (only when idle) ---
        if animation.is_none() {
            let shift = engine.simple_input.key_held(KeyCode::ShiftLeft)
                || engine.simple_input.key_held(KeyCode::ShiftRight);

            let requested = [
                (KeyCode::KeyU, FACE_U),
                (KeyCode::KeyD, FACE_D),
                (KeyCode::KeyF, FACE_F),
                (KeyCode::KeyB, FACE_B),
                (KeyCode::KeyR, FACE_R),
                (KeyCode::KeyL, FACE_L),
            ]
            .iter()
            .find_map(|&(key, face)| {
                engine
                    .simple_input
                    .key_pressed(key)
                    .then_some((face, !shift))
            });

            if let Some((face, clockwise)) = requested {
                let (axis, cw_angle) = FACE_ANIM[face];
                let (layer_axis, layer_val) = FACE_LAYER[face];
                let total_angle = if clockwise { cw_angle } else { -cw_angle };

                let sticker_indices: Vec<usize> = (0..54)
                    .filter(|&i| sticker_data[i].0[layer_axis] == layer_val)
                    .collect();

                let sticker_base_pos: Vec<[f32; 3]> = sticker_indices
                    .iter()
                    .map(|&i| sticker_world_pos(sticker_data[i].0, sticker_data[i].1))
                    .collect();

                let mut cubie_names = Vec::new();
                let mut cubie_base_pos = Vec::new();
                for a in -1..=1i32 {
                    for b in -1..=1i32 {
                        let (x, y, z) = match layer_axis {
                            0 => (layer_val, a, b),
                            1 => (a, layer_val, b),
                            _ => (a, b, layer_val),
                        };
                        if x == 0 && y == 0 && z == 0 {
                            continue;
                        }
                        cubie_names.push(format!("cubie_{}_{}_{}", x + 1, y + 1, z + 1));
                        cubie_base_pos.push([
                            x as f32 * CUBIE_SPACING,
                            y as f32 * CUBIE_SPACING,
                            z as f32 * CUBIE_SPACING,
                        ]);
                    }
                }

                animation = Some(Animation {
                    sticker_indices,
                    sticker_base_pos,
                    cubie_names,
                    cubie_base_pos,
                    axis,
                    total_angle,
                    start: Instant::now(),
                    face,
                    clockwise,
                });
            }
        }
    })?;

    Ok(())
}

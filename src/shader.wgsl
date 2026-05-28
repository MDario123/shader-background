struct Uniforms {
    resolution: vec2f,
    time: f32,
    moon_phase: f32,
    moon_position: vec2f,
    moon_radius: f32,
    _pad0: f32,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

// const uniforms = Uniforms(
//     vec2f(1920.0, 1080.0),
//     0.0,
//     0.8,
//     vec2f(0.7, 0.7),
//     0.06,
//     0.0
// );

const TAU: f32 = 6.28318530718;

// --------------------------------------------------
// Moon
// --------------------------------------------------

const MOON_LIGHT_TILT: f32 = -0.08;

const MOON_LIGHT_EDGE_SOFTNESS: f32 = 0.018;

const MOON_BASE_COLOR = vec3f(0.78, 0.78, 0.72);
const MOON_BASE_LIGHTING = vec2f(0.82, 0.18);

const MOON_EARTHSHINE_COLOR = vec3f(0.035, 0.042, 0.060);
const MOON_EARTHSHINE_LIGHTING = vec2f(0.55, 0.45);

const MOON_GLOW_COLOR = vec3f(0.42, 0.50, 0.72);
const MOON_GLOW_INTENSITY: f32 = 0.10;
const MOON_GLOW_FALLOFF: f32 = 28.0;

const MOON_MIN_RADIUS: f32 = 0.001;

// --------------------------------------------------
// Background
// --------------------------------------------------

const SKY_BASE_COLOR = vec3f(0.010, 0.014, 0.032);
const SKY_GRADIENT_COLOR = vec3f(0.018, 0.022, 0.040);

const STAR_COLOR = vec3f(0.78, 0.86, 1.0);

// --------------------------------------------------
// Stars
// --------------------------------------------------

const STAR_CELL_CENTER = vec2f(0.5, 0.5);

const STAR_HASH_SCALE: f32 = 0.1031;
const STAR_HASH_OFFSET: f32 = 33.33;

const STAR_BASE_SIZE: f32 = 0.128;
const STAR_SIZE_VARIATION: f32 = 0.018;

const STAR_TWINKLE_BASE: f32 = 0.72;
const STAR_TWINKLE_VARIATION: f32 = 0.28;

const STAR_TWINKLE_SPEED_BASE: f32 = 1.2;
const STAR_TWINKLE_SPEED_VARIATION: f32 = 5.0;

const STAR_LAYER_1_SCALE: f32 = 120.0;
const STAR_LAYER_1_THRESHOLD: f32 = 0.970;
const STAR_LAYER_1_INTENSITY: f32 = 0.75;

const STAR_LAYER_2_SCALE: f32 = 210.0;
const STAR_LAYER_2_THRESHOLD: f32 = 0.982;
const STAR_LAYER_2_INTENSITY: f32 = 0.55;
const STAR_LAYER_2_OFFSET = vec2f(3.1, 8.7);

const STAR_LAYER_3_SCALE: f32 = 360.0;
const STAR_LAYER_3_THRESHOLD: f32 = 0.990;
const STAR_LAYER_3_INTENSITY: f32 = 0.35;
const STAR_LAYER_3_OFFSET = vec2f(9.4, 2.3);

// --------------------------------------------------
// Craters / Noise
// --------------------------------------------------

const MOON_SURFACE_NOISE_SCALE: f32 = 18.0;
const MOON_SURFACE_NOISE_AMOUNT: f32 = 0.045;

// --------------------------------------------------
// Fullscreen triangle
// --------------------------------------------------

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4f {
    var positions = array<vec2f, 3>(
        vec2f(-1.0, -1.0),
        vec2f( 3.0, -1.0),
        vec2f(-1.0,  3.0)
    );

    return vec4f(positions[vertex_index], 0.0, 1.0);
}

fn hash21(p: vec2f) -> f32 {
    var p3 = fract(vec3f(p.x, p.y, p.x) * STAR_HASH_SCALE);

    let d = dot(
        p3,
        p3.yzx + vec3f(
            STAR_HASH_OFFSET,
            STAR_HASH_OFFSET,
            STAR_HASH_OFFSET
        )
    );

    p3 = p3 + vec3f(d, d, d);

    return fract((p3.x + p3.y) * p3.z);
}

fn star_layer(p: vec2f, scale: f32, threshold: f32) -> f32 {
    let g = p * scale;
    let id = floor(g);

    let cell = fract(g) - STAR_CELL_CENTER;
    let seed = hash21(id);

    let offset = vec2f(
        hash21(id + vec2f(19.7, 4.2)),
        hash21(id + vec2f(7.1, 81.3))
    ) - STAR_CELL_CENTER;

    let d = length(cell - offset);

    let size =
        STAR_BASE_SIZE -
        STAR_SIZE_VARIATION * hash21(id + vec2f(11.0, 31.0));

    let twinkle =
        STAR_TWINKLE_BASE +
        STAR_TWINKLE_VARIATION *
        sin(
            uniforms.time *
            (
                STAR_TWINKLE_SPEED_BASE +
                seed * STAR_TWINKLE_SPEED_VARIATION
            ) +
            seed * TAU
        );

    return
        (1.0 - smoothstep(0.0, size, d)) *
        step(threshold, seed) *
        twinkle;
}

fn crater(
    p: vec2f,
    center: vec2f,
    radius: f32,
    amount: f32
) -> f32 {
    return amount * (
        1.0 -
        smoothstep(
            radius * 0.25,
            radius,
            length(p - center)
        )
    );
}

fn moon_color(p: vec2f, phase: f32) -> vec3f {
    let z = sqrt(max(0.0, 1.0 - dot(p, p)));

    let n = normalize(vec3f(p.x, p.y, z));

    let a = clamp(phase, 0.0, 1.0) * TAU;

    let lx = sin(a);
    let lz = -cos(a);

    let light = normalize(vec3f(
        lx,
        MOON_LIGHT_TILT * abs(lx),
        lz
    ));

    let lit = smoothstep(
        -MOON_LIGHT_EDGE_SOFTNESS,
         MOON_LIGHT_EDGE_SOFTNESS,
        dot(n, light)
    );

    var marks = 0.0;

    marks += crater(p, vec2f(-0.34,  0.22), 0.16, 0.16);
    marks += crater(p, vec2f( 0.18,  0.30), 0.10, 0.10);
    marks += crater(p, vec2f( 0.30, -0.18), 0.13, 0.13);
    marks += crater(p, vec2f(-0.10, -0.28), 0.08, 0.09);
    marks +=
        MOON_SURFACE_NOISE_AMOUNT *
        hash21(floor(p * MOON_SURFACE_NOISE_SCALE));

    let base =
        MOON_BASE_COLOR *
        (
            MOON_BASE_LIGHTING.x +
            MOON_BASE_LIGHTING.y * z
        ) *
        (1.0 - marks);

    let earthshine =
        MOON_EARTHSHINE_COLOR *
        (
            MOON_EARTHSHINE_LIGHTING.x +
            MOON_EARTHSHINE_LIGHTING.y * z
        );

    return earthshine + (base - earthshine) * lit;
}

@fragment
fn fs_main(
    @builtin(position) frag_coord: vec4f
) -> @location(0) vec4f {

    let res = max(uniforms.resolution, vec2f(1.0, 1.0));

    let uv = vec2f(
        frag_coord.x / res.x,
        1.0 - frag_coord.y / res.y
    );

    let aspect = res.x / res.y;

    var color =
        SKY_BASE_COLOR +
        SKY_GRADIENT_COLOR * (1.0 - uv.y);

    let sky = vec2f(uv.x * aspect, uv.y);

    let stars =
        star_layer(
            sky,
            STAR_LAYER_1_SCALE,
            STAR_LAYER_1_THRESHOLD
        ) * STAR_LAYER_1_INTENSITY +

        star_layer(
            sky + STAR_LAYER_2_OFFSET,
            STAR_LAYER_2_SCALE,
            STAR_LAYER_2_THRESHOLD
        ) * STAR_LAYER_2_INTENSITY +

        star_layer(
            sky + STAR_LAYER_3_OFFSET,
            STAR_LAYER_3_SCALE,
            STAR_LAYER_3_THRESHOLD
        ) * STAR_LAYER_3_INTENSITY;

    color += STAR_COLOR * stars;

    let mp =
        (uv - uniforms.moon_position) *
        vec2f(aspect, 1.0);

    let d = length(mp);

    let radius = max(
        uniforms.moon_radius,
        MOON_MIN_RADIUS
    );

    let feather = 1.5 / min(res.x, res.y);

    let disk =
        1.0 -
        smoothstep(
            radius - feather,
            radius + feather,
            d
        );

    let glow =
        exp(
            -max(d - radius, 0.0) *
            MOON_GLOW_FALLOFF
        ) *
        MOON_GLOW_INTENSITY;

    color += MOON_GLOW_COLOR * glow;

    let local = mp / radius;

    let moon = moon_color(
        local,
        uniforms.moon_phase
    );

    color = color + (moon - color) * disk;

    return vec4f(color, 1.0);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let t = rune_param(0u);
    let p = in.uv * vec2<f32>(1280.0, 360.0);
    var spot = array<vec4<f32>, 4>(
        vec4<f32>(180.0 + 150.0 * sin(t * 0.11), 60.0 + 50.0 * sin(t * 0.17), 420.0, 260.0),
        vec4<f32>(560.0 + 190.0 * sin(t * 0.083), 330.0 + 60.0 * sin(t * 0.13), 460.0, 260.0),
        vec4<f32>(900.0 + 170.0 * sin(t * 0.097), 40.0 + 60.0 * sin(t * 0.15), 430.0, 250.0),
        vec4<f32>(1230.0 + 160.0 * sin(t * 0.121), 320.0 + 50.0 * sin(t * 0.19), 360.0, 260.0)
    );
    var light = array<vec3<f32>, 4>(
        vec3<f32>(31.0, 214.0, 166.0),
        vec3<f32>(59.0, 123.0, 255.0),
        vec3<f32>(181.0, 75.0, 255.0),
        vec3<f32>(255.0, 95.0, 162.0)
    );
    var c = vec3<f32>(10.0, 15.0, 42.0);
    for (var i = 0; i < 4; i++) {
        let s = spot[i];
        // The edge of every light sways a little, like a curtain.
        let sway = 22.0 * sin(p.x * 0.011 + t * 0.35 + f32(i) * 1.7) * min(t, 1.0);
        let d = length(vec2<f32>((p.x - s.x) / s.z, (p.y + sway - s.y) / s.w));
        c = mix(c, light[i], clamp(1.0 - d, 0.0, 1.0));
    }
    let noise = fract(sin(dot(in.pos.xy, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    return rune_from_srgb(vec4<f32>((c + noise) / 255.0, 1.0));
}

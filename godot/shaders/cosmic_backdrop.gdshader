shader_type canvas_item;

uniform float time_scale : hint_range(0.1, 2.0) = 1.0;
uniform float altitude_norm : hint_range(0.0, 1.0) = 0.0;
uniform float camera_scroll : hint_range(0.0, 10000.0) = 0.0;

float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float star_layer(vec2 uv, float scale, float density, float t) {
	vec2 gv = fract(uv * scale) - 0.5;
	vec2 id = floor(uv * scale);
	float n = hash21(id);
	if (n < density) {
		return 0.0;
	}
	vec2 offset = vec2(hash21(id + 13.7), hash21(id + 29.3)) - 0.5;
	float d = length(gv - offset * 0.65);
	float twinkle = 0.62 + 0.38 * sin(t * (1.2 + n * 2.4) + n * 6.28318);
	float core = 1.0 - smoothstep(0.0, 0.08, d);
	return core * twinkle * smoothstep(density, 1.0, n);
}

void fragment() {
	vec2 uv = UV;
	float t = TIME * time_scale;
	float alt = clamp(altitude_norm, 0.0, 1.0);
	float horizon_y = 0.62 + alt * 0.56;

	// 1. Twilight Vaporwave Sky shifting toward deep astral ultraviolet at high altitude
	float sky_t = clamp(uv.y / horizon_y, 0.0, 1.0);
	vec3 sky_top = mix(vec3(0.040, 0.016, 0.120), vec3(0.014, 0.006, 0.058), alt);
	vec3 sky_purple = mix(vec3(0.145, 0.043, 0.290), vec3(0.068, 0.020, 0.175), alt);
	vec3 sky_magenta = mix(vec3(0.390, 0.086, 0.360), vec3(0.165, 0.036, 0.245), alt);
	vec3 sky_horizon = mix(vec3(0.950, 0.240, 0.560), vec3(0.440, 0.110, 0.390), alt * 0.72);

	vec3 sky = mix(sky_top, sky_purple, smoothstep(0.0, 0.42, sky_t));
	sky = mix(sky, sky_magenta, smoothstep(0.38, 0.78, sky_t));
	sky = mix(sky, sky_horizon, smoothstep(0.72, 1.0, sky_t) * 0.68);

	// Soft magenta/cyan high-altitude nebula sheen (altitude_norm > 0.25)
	float nebula_strength = smoothstep(0.25, 0.90, alt);
	if (nebula_strength > 0.001) {
		float neb_y = uv.y - camera_scroll * 0.04;
		float wave_a = sin(uv.x * 4.2 + neb_y * 3.1 + t * 0.18) * cos(uv.x * 2.3 - neb_y * 2.7);
		float wave_b = sin(uv.x * 3.1 - neb_y * 4.4 - t * 0.14) * cos(uv.x * 5.0 + neb_y * 1.9);
		float neb_cyan = smoothstep(-0.15, 0.85, wave_a) * 0.5 + 0.12;
		float neb_mag = smoothstep(-0.10, 0.90, wave_b) * 0.5 + 0.12;
		vec3 neb_col = vec3(0.04, 0.56, 0.86) * neb_cyan * 0.22 + vec3(0.78, 0.12, 0.56) * neb_mag * 0.24;
		sky += neb_col * nebula_strength;
	}

	// 2. Twinkling Sky Stars (scrolling downward cleanly as camera climbs)
	float star_mask = 1.0 - smoothstep(horizon_y - 0.20, horizon_y - 0.05, uv.y);
	float star_boost = 1.0 + alt * 0.95;
	vec2 far_uv = uv + vec2(t * 0.0018, -t * 0.0012 - camera_scroll * 0.08);
	vec2 near_uv = uv + vec2(-t * 0.0025, t * 0.0015 - camera_scroll * 0.16);
	float stars_far = star_layer(far_uv, 26.0, 0.91 - alt * 0.04, t);
	float stars_near = star_layer(near_uv, 15.0, 0.94 - alt * 0.03, t * 1.3);
	sky += vec3(0.55, 0.92, 1.0) * stars_far * 0.34 * star_boost * star_mask;
	sky += vec3(1.0, 0.72, 0.96) * stars_near * 0.40 * star_boost * star_mask;

	// 3. Iconic Striped Retro Sun drifting downward past the camera as you soar
	vec2 sun_center = vec2(0.5, 0.43 + alt * 0.52);
	vec2 sun_delta = (uv - sun_center) * vec2(1.0, 1.65);
	float sun_d = length(sun_delta);
	float sun_r = 0.24;

	// Soft atmospheric sunset bloom behind the sun
	float sun_bloom = exp(-sun_d * sun_d * 10.5);
	sky += vec3(1.0, 0.32, 0.50) * sun_bloom * (0.34 * (1.0 - alt * 0.45));

	// Sun disc with vertical golden-amber -> coral-orange -> hot-magenta gradient
	float disc_edge = 1.0 - smoothstep(sun_r - 0.006, sun_r + 0.006, sun_d);
	float sun_v = clamp((uv.y - (sun_center.y - sun_r / 1.65)) / ((2.0 * sun_r) / 1.65), 0.0, 1.0);
	vec3 sun_top = vec3(1.0, 0.820, 0.400);
	vec3 sun_mid = vec3(1.0, 0.420, 0.420);
	vec3 sun_bot = vec3(1.0, 0.165, 0.616);
	vec3 sun_col = mix(sun_top, sun_mid, smoothstep(0.0, 0.52, sun_v));
	sun_col = mix(sun_col, sun_bot, smoothstep(0.48, 1.0, sun_v));

	// Classic horizontal vaporwave cutout stripes across the lower half (uv.y > sun_center.y)
	float lower_half = smoothstep(sun_center.y, sun_center.y + 0.015, uv.y);
	float lower_prog = clamp((uv.y - sun_center.y) / (sun_r / 1.65), 0.0, 1.0);
	float stripe_phase = lower_prog * 5.6;
	float stripe_f = fract(stripe_phase);
	float stripe_dist = abs(stripe_f - 0.5);
	float gap_half = mix(0.05, 0.28, smoothstep(0.05, 0.95, lower_prog));
	float stripe_aa = 0.04;
	float stripe_cut = 1.0 - smoothstep(gap_half - stripe_aa, gap_half + stripe_aa, stripe_dist);
	float stripe_mask = 1.0 - lower_half * stripe_cut;

	float above_horizon = 1.0 - smoothstep(horizon_y - 0.015, horizon_y, uv.y);
	float sun_mask = disc_edge * stripe_mask * above_horizon;
	sky = mix(sky, sun_col, sun_mask * 0.58);

	// 4. Scrolling 3D Perspective Neon Grid (uv.y >= horizon_y)
	float ground_dy = max(uv.y - horizon_y, 0.004);
	float ground_span = max(1.0 - horizon_y, 0.001);
	float ground_t = clamp((uv.y - horizon_y) / ground_span, 0.0, 1.0);
	vec3 ground_near = vec3(0.086, 0.027, 0.169);
	vec3 ground_far = vec3(0.035, 0.012, 0.094);
	vec3 ground = mix(ground_near, ground_far, smoothstep(0.0, 0.85, ground_t));

	float z = 0.18 / ground_dy;
	float gx = (uv.x - 0.5) * z * 2.6;
	float gz = z - t * 0.85;

	float cell_x = abs(fract(gx - 0.5) - 0.5);
	float cell_z = abs(fract(gz - 0.5) - 0.5);

	float aa_x = clamp(fwidth(gx) * 1.35, 0.015, 0.35);
	float aa_z = clamp(fwidth(gz) * 1.35, 0.015, 0.35);

	float line_x = 1.0 - smoothstep(0.015, 0.015 + aa_x, cell_x);
	float line_z = 1.0 - smoothstep(0.015, 0.015 + aa_z, cell_z);

	float horizon_fade = smoothstep(0.0, 0.07, uv.y - horizon_y);
	vec3 col_grid_x = vec3(0.18, 0.82, 1.0);
	vec3 col_grid_z = vec3(1.0, 0.165, 0.616);

	ground += col_grid_x * line_x * horizon_fade * 0.52;
	ground += col_grid_z * line_z * horizon_fade * 0.46;

	// Subtle purple-magenta haze near the horizon on the ground plane
	ground += vec3(0.65, 0.14, 0.52) * exp(-ground_dy * 18.0) * 0.22;

	// Blend sky and ground cleanly across the horizon
	float is_ground = smoothstep(horizon_y - 0.004, horizon_y + 0.004, uv.y);
	vec3 bg = mix(sky, ground, is_ground);

	// 5. Glowing Neon Magenta-Cyan Horizon Line
	float h_dist = abs(uv.y - horizon_y);
	float h_core = exp(-h_dist * 420.0);
	float h_glow = exp(-h_dist * 55.0);
	vec3 h_col = mix(vec3(1.0, 0.18, 0.62), vec3(0.0, 0.94, 1.0), 0.35 + 0.25 * sin(uv.x * 6.28318 + t * 0.4));
	bg += h_col * h_glow * 0.36;
	bg += mix(h_col, vec3(1.0, 0.88, 0.98), 0.55) * h_core * 0.72;

	// 6. Ultra-Subtle Scanline Sheen
	float scanline = 0.965 + 0.035 * sin(FRAGCOORD.y * 1.6);
	bg *= scanline;

	COLOR = vec4(bg, 1.0);
}

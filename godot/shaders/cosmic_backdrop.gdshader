shader_type canvas_item;

uniform float time_scale : hint_range(0.1, 2.0) = 1.0;
uniform float altitude_norm : hint_range(0.0, 1.0) = 0.0;
uniform float zone_level : hint_range(0.0, 8.0) = 0.0;
uniform float ground_screens : hint_range(0.0, 20.0) = 0.0;
uniform float parallax_scroll = 0.0;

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
	float twinkle = 0.86 + 0.14 * sin(t * (0.45 + n * 0.75) + n * 6.28318);
	float core = 1.0 - smoothstep(0.0, 0.08, d);
	return core * twinkle * smoothstep(density, 1.0, n);
}

void fragment() {
	vec2 uv = UV;
	float t = TIME * time_scale;
	float alt = clamp(altitude_norm, 0.0, 1.0);
	float g_scr = max(ground_screens, 0.0);

	// Ground-locked horizon: rests at 0.66 on the floor, drops smoothly off-screen in exact sync
	// with the camera rising away from the trampoline (zero phase lag, zero floating fake floor).
	float horizon_y = 0.66 + clamp(g_scr * 0.62, 0.0, 0.60);

	// 1. Lo-Fi Pastel Vaporwave Sky (velvety plum -> twilight lavender -> dusty rose -> sunset peach)
	float sky_t = clamp(uv.y / max(horizon_y, 0.01), 0.0, 1.0);
	vec3 sky_top = mix(vec3(0.055, 0.036, 0.115), vec3(0.024, 0.016, 0.068), alt);
	vec3 sky_purple = mix(vec3(0.140, 0.075, 0.240), vec3(0.074, 0.040, 0.165), alt);
	vec3 sky_rose = mix(vec3(0.320, 0.135, 0.310), vec3(0.170, 0.072, 0.235), alt);
	vec3 sky_horizon = mix(vec3(0.680, 0.300, 0.480), vec3(0.360, 0.160, 0.340), alt * 0.65);

	vec3 sky = mix(sky_top, sky_purple, smoothstep(0.0, 0.42, sky_t));
	sky = mix(sky, sky_rose, smoothstep(0.38, 0.78, sky_t));
	sky = mix(sky, sky_horizon, smoothstep(0.72, 1.0, sky_t) * 0.48);

	// Subtle pastel nebula wash at higher altitude (0.04x screen-relative parallax)
	float nebula_strength = smoothstep(0.22, 0.88, alt);
	if (nebula_strength > 0.001) {
		float neb_y = uv.y - parallax_scroll * 0.04;
		float wave_a = sin(uv.x * 3.4 + neb_y * 2.6 + t * 0.06) * cos(uv.x * 2.0 - neb_y * 2.2);
		float wave_b = sin(uv.x * 2.6 - neb_y * 3.5 - t * 0.05) * cos(uv.x * 4.0 + neb_y * 1.6);
		float neb_aqua = smoothstep(-0.15, 0.85, wave_a) * 0.45 + 0.08;
		float neb_rose = smoothstep(-0.10, 0.90, wave_b) * 0.45 + 0.08;
		vec3 neb_col = vec3(0.24, 0.54, 0.68) * neb_aqua * 0.14 + vec3(0.62, 0.28, 0.54) * neb_rose * 0.15;
		sky += neb_col * nebula_strength;
	}

	// 2. Screen-Normalized Parallax Sky Stars (0.08x far, 0.20x near — exact speed ratio at ALL altitudes!)
	float star_mask = 1.0 - smoothstep(horizon_y - 0.20, horizon_y - 0.05, uv.y);
	float star_boost = 1.0 + alt * 0.55;
	vec2 far_uv = vec2(uv.x, uv.y - parallax_scroll * 0.08);
	vec2 near_uv = vec2(uv.x, uv.y - parallax_scroll * 0.20);
	float stars_far = star_layer(far_uv, 22.0, 0.92 - alt * 0.02, t);
	float stars_near = star_layer(near_uv, 13.0, 0.945 - alt * 0.02, t * 1.05);
	sky += vec3(0.64, 0.86, 0.94) * stars_far * 0.26 * star_boost * star_mask;
	sky += vec3(0.94, 0.78, 0.92) * stars_near * 0.30 * star_boost * star_mask;

	// 3. Soft Pastel Striped Retro Sun (0.16x distant cosmic parallax)
	vec2 sun_center = vec2(0.5, 0.44 + clamp(g_scr * 0.16, 0.0, 0.34));
	vec2 sun_delta = (uv - sun_center) * vec2(1.0, 1.65);
	float sun_d = length(sun_delta);
	float sun_r = 0.23;

	float sun_bloom = exp(-sun_d * sun_d * 9.5);
	sky += vec3(0.84, 0.42, 0.56) * sun_bloom * (0.22 * (1.0 - alt * 0.30));

	float disc_edge = 1.0 - smoothstep(sun_r - 0.008, sun_r + 0.008, sun_d);
	float sun_v = clamp((uv.y - (sun_center.y - sun_r / 1.65)) / ((2.0 * sun_r) / 1.65), 0.0, 1.0);
	vec3 sun_top = vec3(0.98, 0.82, 0.56);
	vec3 sun_mid = vec3(0.94, 0.54, 0.58);
	vec3 sun_bot = vec3(0.82, 0.34, 0.62);
	vec3 sun_col = mix(sun_top, sun_mid, smoothstep(0.0, 0.52, sun_v));
	sun_col = mix(sun_col, sun_bot, smoothstep(0.48, 1.0, sun_v));

	// Gentle, low-contrast atmospheric sunset bands (softened to avoid pattern-glare behind orb)
	float lower_half = smoothstep(sun_center.y, sun_center.y + 0.028, uv.y);
	float lower_prog = clamp((uv.y - sun_center.y) / (sun_r / 1.65), 0.0, 1.0);
	float stripe_phase = lower_prog * 4.2;
	float stripe_f = fract(stripe_phase);
	float stripe_dist = abs(stripe_f - 0.5);
	float gap_half = mix(0.06, 0.22, smoothstep(0.05, 0.95, lower_prog));
	float stripe_aa = 0.095;
	float stripe_cut = 1.0 - smoothstep(max(0.0, gap_half - stripe_aa), gap_half + stripe_aa, stripe_dist);
	float stripe_mask = 1.0 - lower_half * stripe_cut * 0.42;

	float above_horizon = 1.0 - smoothstep(horizon_y - 0.025, horizon_y, uv.y);
	float sun_mask = disc_edge * stripe_mask * above_horizon;
	sky = mix(sky, sun_col, sun_mask * 0.30);

	// 3b. Calm, Stationary Atmospheric Sky Zone Landmarks (zero bobbing, soft pastel contrast)
	// Zone 1+ (Sunset Cloudline): soft velvety silhouette cloud banks resting near the horizon
	float cloud_vis = smoothstep(0.4, 1.2, zone_level) * (1.0 - smoothstep(3.2, 4.5, zone_level));
	if (cloud_vis > 0.001) {
		float cx = uv.x * 3.2 + t * 0.012;
		float hill_a = 0.036 * sin(cx * 2.1) + 0.022 * cos(cx * 3.7 + 1.2);
		float hill_b = 0.026 * sin(cx * 2.9 - 0.8) + 0.016 * cos(cx * 5.1);
		float cloud_top_a = horizon_y - 0.065 + hill_a;
		float cloud_top_b = horizon_y - 0.035 + hill_b;
		float mask_a = smoothstep(cloud_top_a - 0.025, cloud_top_a + 0.025, uv.y) * above_horizon;
		float mask_b = smoothstep(cloud_top_b - 0.020, cloud_top_b + 0.020, uv.y) * above_horizon;
		sky = mix(sky, vec3(0.24, 0.12, 0.30), mask_a * 0.28 * cloud_vis);
		sky = mix(sky, vec3(0.36, 0.16, 0.36), mask_b * 0.26 * cloud_vis);
	}

	// Zone 4+ (Lunar Horizon): serene distant pastel crescent moon high in upper-left sky
	float moon_vis = smoothstep(3.3, 4.2, zone_level);
	if (moon_vis > 0.001) {
		vec2 moon_c = vec2(0.20, 0.20);
		vec2 moon_d = (uv - moon_c) * vec2(1.0, 1.72);
		float md = length(moon_d);
		float cut_d = length(moon_d - vec2(0.026, -0.012));
		float moon_body = 1.0 - smoothstep(0.052, 0.060, md);
		float moon_cut = 1.0 - smoothstep(0.044, 0.056, cut_d);
		float crescent = clamp(moon_body - moon_cut * 0.88, 0.0, 1.0);
		float moon_halo = exp(-md * md * 90.0) * 0.16;
		sky += vec3(0.76, 0.86, 0.98) * moon_halo * moon_vis;
		sky = mix(sky, vec3(0.92, 0.90, 0.98), crescent * 0.52 * moon_vis);
	}

	// Zone 5+ (Deep Nebula): ultra-gentle pastel aurora curtain high in the twilight sky
	float aurora_vis = smoothstep(4.4, 5.4, zone_level);
	if (aurora_vis > 0.001) {
		float ribbon_y = 0.24 + 0.045 * sin(uv.x * 4.2 + t * 0.08) + 0.02 * cos(uv.x * 7.0 - t * 0.05);
		float dist_r = abs(uv.y - ribbon_y);
		float band = exp(-dist_r * dist_r * 160.0);
		vec3 aurora_col = mix(vec3(0.30, 0.78, 0.86), vec3(0.84, 0.44, 0.78), 0.5 + 0.5 * sin(uv.x * 3.14159 + t * 0.07));
		sky += aurora_col * band * 0.18 * aurora_vis;
	}

	// 4. Grounded, Stationary 3D Lo-Fi Perspective Grid (no conflicting treadmill Z-scroll!)
	float ground_dy = max(uv.y - horizon_y, 0.004);
	float ground_span = max(1.0 - horizon_y, 0.001);
	float ground_t = clamp((uv.y - horizon_y) / ground_span, 0.0, 1.0);
	vec3 ground_near = vec3(0.095, 0.048, 0.165);
	vec3 ground_far = vec3(0.045, 0.024, 0.095);
	vec3 ground = mix(ground_near, ground_far, smoothstep(0.0, 0.85, ground_t));

	float z = 0.18 / ground_dy;
	float gx = (uv.x - 0.5) * z * 2.4;
	float gz = z;

	float cell_x = abs(fract(gx - 0.5) - 0.5);
	float cell_z = abs(fract(gz - 0.5) - 0.5);

	float aa_x = clamp(fwidth(gx) * 1.45, 0.02, 0.35);
	float aa_z = clamp(fwidth(gz) * 1.45, 0.02, 0.35);

	float line_x = 1.0 - smoothstep(0.015, 0.015 + aa_x, cell_x);
	float line_z = 1.0 - smoothstep(0.015, 0.015 + aa_z, cell_z);

	float horizon_fade = smoothstep(0.0, 0.09, uv.y - horizon_y);
	vec3 col_grid_x = vec3(0.45, 0.72, 0.86);
	vec3 col_grid_z = vec3(0.72, 0.42, 0.68);

	ground += col_grid_x * line_x * horizon_fade * 0.09;
	ground += col_grid_z * line_z * horizon_fade * 0.08;

	// Soft twilight mist near horizon
	ground += vec3(0.48, 0.20, 0.44) * exp(-ground_dy * 16.0) * 0.11;

	float is_ground = smoothstep(horizon_y - 0.008, horizon_y + 0.008, uv.y);
	vec3 bg = mix(sky, ground, is_ground);

	// 5. Gentle Pastel Horizon Glow
	float h_dist = abs(uv.y - horizon_y);
	float h_core = exp(-h_dist * 260.0);
	float h_glow = exp(-h_dist * 40.0);
	vec3 h_col = mix(vec3(0.84, 0.44, 0.68), vec3(0.50, 0.80, 0.90), 0.35 + 0.10 * sin(uv.x * 3.14159 + t * 0.06));
	bg += h_col * h_glow * 0.12;
	bg += mix(h_col, vec3(0.95, 0.88, 0.96), 0.35) * h_core * 0.18;

	COLOR = vec4(bg, 1.0);
}

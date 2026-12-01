shader_type canvas_item;

uniform float time_scale : hint_range(0.1, 2.0) = 1.0;
uniform float altitude_norm : hint_range(0.0, 1.0) = 0.0;
uniform float zone_level : hint_range(0.0, 8.0) = 0.0;
uniform float biome_progress : hint_range(0.0, 1.0) = 0.0;
uniform float ground_screens : hint_range(0.0, 20.0) = 0.0;
uniform float parallax_scroll = 0.0;
uniform float reduced_motion : hint_range(0.0, 1.0) = 0.0;
uniform float viewport_aspect : hint_range(0.25, 4.0) = 0.5625;
uniform int theme_id = 0;

float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float star_layer(vec2 uv, float scale, float density, float t, float motion_scale) {
	vec2 gv = fract(uv * scale) - 0.5;
	vec2 id = floor(uv * scale);
	float n = hash21(id);
	if (n < density) {
		return 0.0;
	}
	vec2 offset = vec2(hash21(id + 13.7), hash21(id + 29.3)) - 0.5;
	float d = length(gv - offset * 0.65);
	float twinkle = mix(1.0, 0.88 + 0.12 * sin(t * (0.40 + n * 0.65) + n * 6.28318), motion_scale);
	float core = 1.0 - smoothstep(0.0, 0.08, d);
	return core * twinkle * smoothstep(density, 1.0, n);
}

void fragment() {
	vec2 uv = UV;
	float t = TIME * time_scale;
	float motion_scale = 1.0 - clamp(reduced_motion, 0.0, 1.0);
	float t_motion = t * motion_scale;
	float alt = clamp(altitude_norm, 0.0, 1.0);
	float bp = clamp(biome_progress, 0.0, 1.0);

	// Ultra-slow biome horizon glide: stays anchored at 0.66 below ~60m (bp == 0), then
	// glides gently downward off-screen as you enter upper atmosphere & orbit (zero bounce bobbing!).
	float horizon_shift = smoothstep(0.04, 0.52, bp) * 0.42;
	float horizon_y = 0.66 + horizon_shift;
	float ground_presence = 1.0 - smoothstep(0.24, 0.50, bp);

	// 1. Shifting Atmospheric-to-Cosmic Vaporwave Sky (4 calm lo-fi palettes via theme_id)
	float sky_t = clamp(uv.y / max(min(horizon_y, 1.0), 0.01), 0.0, 1.0);
	float deep_t = clamp(max(alt, bp), 0.0, 1.0);

	vec3 t_sky_top = vec3(0.055, 0.036, 0.115);
	vec3 t_sky_mid = vec3(0.140, 0.075, 0.240);
	vec3 t_sky_low = vec3(0.320, 0.135, 0.310);
	vec3 t_sky_hor = vec3(0.680, 0.300, 0.480);
	vec3 t_sun_top = vec3(0.98, 0.82, 0.56);
	vec3 t_sun_mid = vec3(0.94, 0.54, 0.58);
	vec3 t_sun_bot = vec3(0.82, 0.34, 0.62);
	vec3 t_neb_a = vec3(0.22, 0.54, 0.70);
	vec3 t_neb_b = vec3(0.64, 0.28, 0.56);
	vec3 t_grid_x = vec3(0.45, 0.72, 0.86);
	vec3 t_grid_z = vec3(0.72, 0.42, 0.68);

	if (theme_id == 1) {
		// Kyoto Sakura: serene dusk plum & soft cherry-blossom twilight
		t_sky_top = vec3(0.075, 0.038, 0.095);
		t_sky_mid = vec3(0.195, 0.088, 0.190);
		t_sky_low = vec3(0.390, 0.175, 0.275);
		t_sky_hor = vec3(0.780, 0.440, 0.560);
		t_sun_top = vec3(0.99, 0.90, 0.84);
		t_sun_mid = vec3(0.96, 0.68, 0.76);
		t_sun_bot = vec3(0.84, 0.42, 0.58);
		t_neb_a = vec3(0.72, 0.44, 0.62);
		t_neb_b = vec3(0.88, 0.56, 0.68);
		t_grid_x = vec3(0.86, 0.62, 0.74);
		t_grid_z = vec3(0.68, 0.46, 0.72);
	} else if (theme_id == 2) {
		// Mint Cyber: cool tranquil deep teal, seafoam & lavender mist
		t_sky_top = vec3(0.024, 0.068, 0.095);
		t_sky_mid = vec3(0.055, 0.145, 0.185);
		t_sky_low = vec3(0.115, 0.265, 0.285);
		t_sky_hor = vec3(0.280, 0.560, 0.540);
		t_sun_top = vec3(0.84, 0.98, 0.92);
		t_sun_mid = vec3(0.46, 0.88, 0.84);
		t_sun_bot = vec3(0.32, 0.64, 0.78);
		t_neb_a = vec3(0.22, 0.68, 0.62);
		t_neb_b = vec3(0.46, 0.44, 0.78);
		t_grid_x = vec3(0.42, 0.86, 0.78);
		t_grid_z = vec3(0.48, 0.64, 0.86);
	} else if (theme_id == 3) {
		// Warm Amber: cozy lo-fi golden-hour espresso & honey horizon
		t_sky_top = vec3(0.078, 0.042, 0.052);
		t_sky_mid = vec3(0.175, 0.092, 0.095);
		t_sky_low = vec3(0.340, 0.165, 0.140);
		t_sky_hor = vec3(0.720, 0.410, 0.260);
		t_sun_top = vec3(1.00, 0.90, 0.62);
		t_sun_mid = vec3(0.95, 0.64, 0.40);
		t_sun_bot = vec3(0.80, 0.38, 0.36);
		t_neb_a = vec3(0.74, 0.52, 0.32);
		t_neb_b = vec3(0.68, 0.36, 0.42);
		t_grid_x = vec3(0.88, 0.68, 0.46);
		t_grid_z = vec3(0.76, 0.46, 0.44);
	}

	vec3 sky_top = mix(t_sky_top, t_sky_top * 0.32, deep_t);
	vec3 sky_purple = mix(t_sky_mid, t_sky_mid * 0.36, deep_t);
	vec3 sky_rose = mix(t_sky_low, t_sky_low * 0.38, deep_t);
	vec3 sky_horizon = mix(t_sky_hor, t_sky_hor * 0.38, deep_t * 0.80);

	vec3 sky = mix(sky_top, sky_purple, smoothstep(0.0, 0.42, sky_t));
	sky = mix(sky, sky_rose, smoothstep(0.38, 0.78, sky_t));
	sky = mix(sky, sky_horizon, smoothstep(0.72, 1.0, sky_t) * (0.48 * (1.0 - bp * 0.55)));

	// Deep cosmic nebula wash emerging smoothly in upper orbit / deep space
	float nebula_strength = smoothstep(0.45, 0.92, bp);
	if (nebula_strength > 0.001) {
		float neb_y = uv.y + bp * 0.10;
		float wave_a = sin(uv.x * 3.2 + neb_y * 2.4 + t_motion * 0.05) * cos(uv.x * 1.9 - neb_y * 2.1);
		float wave_b = sin(uv.x * 2.4 - neb_y * 3.2 - t_motion * 0.04) * cos(uv.x * 3.8 + neb_y * 1.5);
		float neb_aqua = smoothstep(-0.15, 0.85, wave_a) * 0.45 + 0.08;
		float neb_rose = smoothstep(-0.10, 0.90, wave_b) * 0.45 + 0.08;
		vec3 neb_col = t_neb_a * neb_aqua * 0.16 + t_neb_b * neb_rose * 0.17;
		sky += neb_col * nebula_strength;
	}

	// 2. Calm Deep-Sky Starfield (ultra-gentle downward drift tied only to slow biome_progress)
	float asp = max(viewport_aspect, 0.25);
	float asp_scale = asp / 0.5625;
	float star_mask = mix(1.0 - smoothstep(min(horizon_y, 1.0) - 0.20, min(horizon_y, 1.0) - 0.05, uv.y), 1.0, smoothstep(0.25, 0.55, bp));
	float star_boost = 1.0 + deep_t * 0.85;
	float star_x = (uv.x - 0.5) * asp_scale + 0.5;
	vec2 far_uv = vec2(star_x, uv.y - bp * 0.12);
	vec2 near_uv = vec2(star_x, uv.y - bp * 0.24);
	float stars_far = star_layer(far_uv, 22.0, 0.92 - deep_t * 0.03, t, motion_scale);
	float stars_near = star_layer(near_uv, 13.0, 0.945 - deep_t * 0.025, t * 1.05, motion_scale);
	sky += vec3(0.64, 0.86, 0.94) * stars_far * 0.26 * star_boost * star_mask;
	sky += vec3(0.94, 0.78, 0.92) * stars_near * 0.30 * star_boost * star_mask;

	// 3. Soft Pastel Retro Sun (glides glacially downward & softens as you leave the atmosphere)
	float sun_fade = 1.0 - smoothstep(0.32, 0.68, bp);
	if (sun_fade > 0.001) {
		vec2 sun_center = vec2(0.5, 0.44 + smoothstep(0.05, 0.65, bp) * 0.26);
		vec2 sun_delta = (uv - sun_center) * vec2(asp, 1.0);
		float sun_d = length(sun_delta);
		float sun_r = 0.138;

		float sun_bloom = exp(-sun_d * sun_d * 27.0);
		sky += t_sun_mid * sun_bloom * 0.20 * sun_fade;

		float disc_edge = 1.0 - smoothstep(sun_r - 0.005, sun_r + 0.005, sun_d);
		float sun_v = clamp((uv.y - (sun_center.y - sun_r)) / (2.0 * sun_r), 0.0, 1.0);
		vec3 sun_col = mix(t_sun_top, t_sun_mid, smoothstep(0.0, 0.52, sun_v));
		sun_col = mix(sun_col, t_sun_bot, smoothstep(0.48, 1.0, sun_v));

		float lower_half = smoothstep(sun_center.y, sun_center.y + 0.028, uv.y);
		float lower_prog = clamp((uv.y - sun_center.y) / sun_r, 0.0, 1.0);
		float stripe_phase = lower_prog * 4.2;
		float stripe_f = fract(stripe_phase);
		float stripe_dist = abs(stripe_f - 0.5);
		float gap_half = mix(0.06, 0.22, smoothstep(0.05, 0.95, lower_prog));
		float stripe_aa = 0.095;
		float stripe_cut = 1.0 - smoothstep(max(0.0, gap_half - stripe_aa), gap_half + stripe_aa, stripe_dist);
		float stripe_mask = 1.0 - lower_half * stripe_cut * 0.42;

		float above_horizon = 1.0 - smoothstep(horizon_y - 0.025, horizon_y, uv.y);
		float sun_mask = disc_edge * stripe_mask * above_horizon;
		sky = mix(sky, sun_col, sun_mask * 0.30 * sun_fade);
	}

	// 3b. Shifting Biome Landmarks (ultra-calm, non-bobbing, smoothly phased across altitudes)
	// Cloudline Biome (~80m -> 2km): velvety pastel cloud banks drifting gently below
	float cloud_vis = smoothstep(0.03, 0.16, bp) * (1.0 - smoothstep(0.32, 0.50, bp));
	if (cloud_vis > 0.001) {
		float cloud_drop = smoothstep(0.10, 0.48, bp) * 0.26;
		float cx = (uv.x - 0.5) * asp_scale * 3.2 + 1.6 + t_motion * 0.012;
		float hill_a = 0.036 * sin(cx * 2.1) + 0.022 * cos(cx * 3.7 + 1.2);
		float hill_b = 0.026 * sin(cx * 2.9 - 0.8) + 0.016 * cos(cx * 5.1);
		float cloud_top_a = 0.60 + cloud_drop + hill_a;
		float cloud_top_b = 0.64 + cloud_drop + hill_b;
		float above_h = 1.0 - smoothstep(horizon_y - 0.02, horizon_y + 0.01, uv.y);
		float mask_a = smoothstep(cloud_top_a - 0.025, cloud_top_a + 0.025, uv.y) * above_h;
		float mask_b = smoothstep(cloud_top_b - 0.020, cloud_top_b + 0.020, uv.y) * above_h;
		sky = mix(sky, vec3(0.24, 0.12, 0.30), mask_a * 0.30 * cloud_vis);
		sky = mix(sky, vec3(0.36, 0.16, 0.36), mask_b * 0.28 * cloud_vis);
	}

	// Orbital Planet Horizon Arc (~2km -> 1Mm): serene curved pastel planet limb along lower edge
	float planet_vis = smoothstep(0.36, 0.56, bp) * (1.0 - smoothstep(0.84, 0.98, bp));
	if (planet_vis > 0.001) {
		vec2 p_center = vec2(0.5, 1.56 + smoothstep(0.50, 0.95, bp) * 0.18);
		float p_dist = length((uv - p_center) * vec2(asp_scale, 1.15));
		float p_r = 0.80;
		float p_body = 1.0 - smoothstep(p_r - 0.012, p_r + 0.012, p_dist);
		float p_rim = exp(-abs(p_dist - p_r) * 48.0);
		vec3 p_col = mix(vec3(0.06, 0.04, 0.14), vec3(0.14, 0.10, 0.26), smoothstep(p_r - 0.12, p_r, p_dist));
		sky = mix(sky, p_col, p_body * 0.78 * planet_vis);
		sky += vec3(0.42, 0.80, 0.92) * p_rim * 0.28 * planet_vis;
	}

	// Lunar Horizon Crescent (~5km+): calm pastel crescent moon in upper-left sky
	float moon_vis = max(smoothstep(0.42, 0.62, bp), smoothstep(3.3, 4.2, zone_level) * 0.65);
	if (moon_vis > 0.001) {
		vec2 moon_c = vec2(0.5 - 0.30 / max(asp_scale, 1.0), 0.20 + smoothstep(0.55, 1.0, bp) * 0.08);
		vec2 moon_d = (uv - moon_c) * vec2(asp, 1.0);
		float md = length(moon_d);
		float cut_d = length(moon_d - vec2(0.015, -0.007));
		float moon_body = 1.0 - smoothstep(0.030, 0.035, md);
		float moon_cut = 1.0 - smoothstep(0.0255, 0.0325, cut_d);
		float crescent = clamp(moon_body - moon_cut * 0.88, 0.0, 1.0);
		float moon_halo = exp(-md * md * 270.0) * 0.16;
		sky += vec3(0.76, 0.86, 0.98) * moon_halo * moon_vis;
		sky = mix(sky, vec3(0.92, 0.90, 0.98), crescent * 0.52 * moon_vis);
	}

	// Deep Space Ringed Gas Giant (~100km+): serene pastel ringed planet in upper-right cosmos
	float giant_vis = smoothstep(0.64, 0.84, bp);
	if (giant_vis > 0.001) {
		vec2 gc = vec2(0.5 + 0.28 / max(asp_scale, 1.0), 0.26);
		vec2 gd = (uv - gc) * vec2(asp, 1.0);
		float g_dist = length(gd);
		float g_disc = 1.0 - smoothstep(0.042, 0.0465, g_dist);
		vec3 g_col = mix(vec3(0.42, 0.22, 0.50), vec3(0.84, 0.54, 0.72), smoothstep(-0.041, 0.041, gd.x - gd.y * 0.5));
		// Tilted planetary ring
		float ca = cos(0.32);
		float sa = sin(0.32);
		vec2 rd = vec2(gd.x * ca - gd.y * sa, (gd.x * sa + gd.y * ca) * 3.6);
		float r_len = length(rd);
		float ring_band = smoothstep(0.061, 0.0685, r_len) * (1.0 - smoothstep(0.096, 0.104, r_len));
		float ring_front = smoothstep(-0.012, 0.023, gd.y);
		sky = mix(sky, vec3(0.76, 0.84, 0.96), ring_band * (1.0 - g_disc) * 0.34 * giant_vis);
		sky = mix(sky, g_col, g_disc * 0.58 * giant_vis);
		sky = mix(sky, vec3(0.86, 0.78, 0.96), ring_band * g_disc * ring_front * 0.36 * giant_vis);
	}

	// Deep Nebula Aurora Ribbon (~100km+ / Zone 5+)
	float aurora_vis = max(smoothstep(0.62, 0.82, bp), smoothstep(4.4, 5.4, zone_level) * 0.65);
	if (aurora_vis > 0.001) {
		float ribbon_y = 0.24 + 0.045 * sin(uv.x * 4.2 + t_motion * 0.07) + 0.02 * cos(uv.x * 7.0 - t_motion * 0.04);
		float dist_r = abs(uv.y - ribbon_y);
		float band = exp(-dist_r * dist_r * 160.0);
		vec3 aurora_col = mix(vec3(0.30, 0.78, 0.86), vec3(0.84, 0.44, 0.78), 0.5 + 0.5 * sin(uv.x * 3.14159 + t_motion * 0.06));
		sky += aurora_col * band * 0.18 * aurora_vis;
	}

	// 4. Soft Stationary 3D Lo-Fi Perspective Floor Grid (fades cleanly as you enter orbit)
	vec3 bg = sky;
	if (ground_presence > 0.001 && horizon_y < 1.02) {
		float ground_dy = max(uv.y - horizon_y, 0.004);
		float ground_span = max(1.0 - horizon_y, 0.001);
		float ground_t = clamp((uv.y - horizon_y) / ground_span, 0.0, 1.0);
		vec3 ground_near = vec3(0.095, 0.048, 0.165);
		vec3 ground_far = vec3(0.045, 0.024, 0.095);
		vec3 ground = mix(ground_near, ground_far, smoothstep(0.0, 0.85, ground_t));

		float z = 0.18 / ground_dy;
		float gx = (uv.x - 0.5) * asp_scale * z * 2.4;
		float gz = z;

		float cell_x = abs(fract(gx - 0.5) - 0.5);
		float cell_z = abs(fract(gz - 0.5) - 0.5);

		float aa_x = clamp(fwidth(gx) * 1.45, 0.02, 0.35);
		float aa_z = clamp(fwidth(gz) * 1.45, 0.02, 0.35);

		float line_x = 1.0 - smoothstep(0.015, 0.015 + aa_x, cell_x);
		float line_z = 1.0 - smoothstep(0.015, 0.015 + aa_z, cell_z);

		float horizon_fade = smoothstep(0.0, 0.09, uv.y - horizon_y);
		ground += t_grid_x * line_x * horizon_fade * 0.09;
		ground += t_grid_z * line_z * horizon_fade * 0.08;
		ground += t_sky_low * exp(-ground_dy * 16.0) * 0.16;

		float is_ground = smoothstep(horizon_y - 0.008, horizon_y + 0.008, uv.y) * ground_presence;
		bg = mix(sky, ground, is_ground);

		// 5. Gentle Pastel Horizon Glow
		float h_dist = abs(uv.y - horizon_y);
		float h_core = exp(-h_dist * 260.0);
		float h_glow = exp(-h_dist * 40.0);
		vec3 h_col = mix(t_grid_z, t_grid_x, 0.35 + 0.10 * sin(uv.x * 3.14159 + t_motion * 0.06));
		bg += h_col * h_glow * 0.12 * ground_presence;
		bg += mix(h_col, vec3(0.95, 0.88, 0.96), 0.35) * h_core * 0.18 * ground_presence;
	}

	COLOR = vec4(bg, 1.0);
}

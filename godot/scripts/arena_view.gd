class_name ArenaView
extends Control

signal chamber_tapped(norm_x: float, norm_y: float)

const PLAYFIELD_PAD_X := 16.0
const PLAYFIELD_PAD_Y := 10.0
const MAX_TRAIL_POINTS := 18
const MAX_POPUPS := 24
const MAX_RIPPLES := 48
const MAX_SHOCKWAVES := 12
const TRAMPOLINE_SEGMENTS := 24

var _balls: Array = []
var _trails: Dictionary = {} # ball_id (int) -> Array[Vector2]
var _wall_glow: PackedFloat32Array = PackedFloat32Array([0.0, 0.0, 0.0, 0.0])
var _wall_hue: PackedFloat32Array = PackedFloat32Array([0.55, 0.55, 0.55, 0.55])
var _ripples: Array[Dictionary] = []
var _shockwaves: Array[Dictionary] = []
var _popups: Array[Dictionary] = []

# Cached playfield & upgrade geometry from HUD snapshot
var _trampoline_level: int = 0
var _trampoline_flex: float = 0.0
var _trampoline_hit_x: float = 0.5
var _enclosure_level: int = 0
var _has_ceiling: bool = false
var _ceiling_y: float = -1.0
var _has_side_walls: bool = false
var _floor_y: float = 0.86
var _box_left_x: float = 0.12
var _box_right_x: float = 0.88

var _hint_alpha: float = 0.78
var _has_tapped: bool = false
var _elapsed: float = 0.0


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	clip_contents = false


func get_chamber_rect() -> Rect2:
	var avail_w := maxf(40.0, size.x - PLAYFIELD_PAD_X * 2.0)
	var avail_h := maxf(40.0, size.y - PLAYFIELD_PAD_Y * 2.0)
	return Rect2(Vector2(PLAYFIELD_PAD_X, PLAYFIELD_PAD_Y), Vector2(avail_w, avail_h))


func _gui_input(event: InputEvent) -> void:
	# Skip synthetic mouse<->touch emulation events (device == -1) to prevent double triggers.
	if event.device == -1:
		return

	var tap_pos := Vector2.ZERO
	var is_tap := false

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_LEFT and mb.pressed:
			tap_pos = mb.position
			is_tap = true
	elif event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		if st.pressed:
			tap_pos = st.position
			is_tap = true

	if not is_tap:
		return

	var rect := get_chamber_rect()
	if not rect.has_point(tap_pos):
		return

	var nx := clampf((tap_pos.x - rect.position.x) / rect.size.x, 0.0, 1.0)
	var ny := clampf((tap_pos.y - rect.position.y) / rect.size.y, 0.0, 1.0)
	_has_tapped = true
	chamber_tapped.emit(nx, ny)
	accept_event()


func update_state(balls: Array, hud: Dictionary, dt: float) -> void:
	_elapsed += dt
	_balls = balls

	if not hud.is_empty():
		_trampoline_level = int(hud.get("trampoline_level", 0))
		_trampoline_flex = float(hud.get("trampoline_flex", 0.0))
		_trampoline_hit_x = float(hud.get("trampoline_hit_x", 0.5))
		_enclosure_level = int(hud.get("enclosure_level", 0))
		_has_ceiling = bool(hud.get("has_ceiling", false))
		_ceiling_y = float(hud.get("ceiling_y", -1.0))
		_has_side_walls = bool(hud.get("has_side_walls", false))
		_floor_y = float(hud.get("floor_y", 0.86))
		_box_left_x = float(hud.get("box_left_x", 0.12))
		_box_right_x = float(hud.get("box_right_x", 0.88))

	# Fade hint smoothly once player has tapped
	if _has_tapped and _hint_alpha > 0.0:
		_hint_alpha = maxf(0.0, _hint_alpha - dt * 2.4)

	# Decay wall edge glows
	for i in range(4):
		if _wall_glow[i] > 0.0:
			_wall_glow[i] = maxf(0.0, _wall_glow[i] - dt * 3.2)

	# Update per-ball motion trails (and prune removed balls)
	var active_ids: Dictionary = {}
	for b in _balls:
		var ball_id: int = int(b.get("id", 0))
		active_ids[ball_id] = true
		var pos := Vector2(float(b.get("x", 0.5)), float(b.get("y", 0.5)))
		if not _trails.has(ball_id):
			_trails[ball_id] = []
		var trail: Array = _trails[ball_id]
		trail.append(pos)
		if trail.size() > MAX_TRAIL_POINTS:
			trail.pop_front()

	var stale_ids: Array = []
	for existing_id in _trails.keys():
		if not active_ids.has(existing_id):
			stale_ids.append(existing_id)
	for stale_id in stale_ids:
		_trails.erase(stale_id)

	# Advance ripples
	for i in range(_ripples.size() - 1, -1, -1):
		var r := _ripples[i]
		r["age"] = float(r["age"]) + dt
		if float(r["age"]) >= float(r["duration"]):
			_ripples.remove_at(i)

	# Advance shockwaves
	for i in range(_shockwaves.size() - 1, -1, -1):
		var sw := _shockwaves[i]
		sw["age"] = float(sw["age"]) + dt
		if float(sw["age"]) >= float(sw["duration"]):
			_shockwaves.remove_at(i)

	# Advance popups
	for i in range(_popups.size() - 1, -1, -1):
		var p := _popups[i]
		p["age"] = float(p["age"]) + dt
		if float(p["age"]) >= float(p["duration"]):
			_popups.remove_at(i)

	queue_redraw()


func add_bounces(bounces: Array) -> void:
	for b in bounces:
		var wall_idx := clampi(int(b.get("wall", 0)), 0, 3)
		var hue := float(b.get("hue", 0.55))
		var bx := float(b.get("x", 0.5))
		var by := float(b.get("y", 0.5))
		var label := String(b.get("energy_label", ""))

		_wall_glow[wall_idx] = 1.0
		_wall_hue[wall_idx] = hue

		if _ripples.size() >= MAX_RIPPLES:
			_ripples.pop_front()
		_ripples.append({
			"x": bx,
			"y": by,
			"hue": hue,
			"age": 0.0,
			"duration": 0.48,
			"max_radius": 0.095,
		})

		if not label.is_empty():
			var px := clampf(bx, 0.10, 0.90)
			var py := clampf(by, 0.08, 0.90)
			var popup_col := Color(0.22, 0.96, 1.0, 1.0).lerp(_vapor_orb_color(hue), 0.28)
			_spawn_popup(px, py, label, popup_col, 0.72)


func add_shockwave(shock: Dictionary) -> void:
	if shock.is_empty():
		return
	var sx := float(shock.get("x", 0.5))
	var sy := float(shock.get("y", 0.5))
	var radius := maxf(0.08, float(shock.get("radius", 0.22)))
	var label := String(shock.get("energy_label", ""))

	if _shockwaves.size() >= MAX_SHOCKWAVES:
		_shockwaves.pop_front()
	_shockwaves.append({
		"x": sx,
		"y": sy,
		"radius": radius,
		"age": 0.0,
		"duration": 0.55,
	})

	if not label.is_empty():
		_spawn_popup(clampf(sx, 0.12, 0.88), clampf(sy, 0.08, 0.88), label, Color(1.0, 0.80, 0.36, 1.0), 0.90)


func clear_effects() -> void:
	_trails.clear()
	_ripples.clear()
	_shockwaves.clear()
	_popups.clear()
	for i in range(4):
		_wall_glow[i] = 0.0
	_has_tapped = false
	_hint_alpha = 0.78
	queue_redraw()


func _spawn_popup(nx: float, ny: float, text: String, color: Color, duration: float) -> void:
	if _popups.size() >= MAX_POPUPS:
		_popups.pop_front()
	_popups.append({
		"x": nx,
		"y": ny,
		"text": text,
		"color": color,
		"age": 0.0,
		"duration": duration,
	})


func _to_screen(rect: Rect2, nx: float, ny: float) -> Vector2:
	return rect.position + Vector2(nx * rect.size.x, ny * rect.size.y)


func _ball_to_screen(rect: Rect2, nx: float, ny: float, norm_r: float, orb_r: float) -> Vector2:
	var min_nx := _box_left_x + norm_r
	var max_nx := _box_right_x - norm_r
	var tx := clampf((nx - min_nx) / maxf(max_nx - min_nx, 0.001), 0.0, 1.0)
	var screen_left := rect.position.x + _box_left_x * rect.size.x + orb_r
	var screen_right := rect.position.x + _box_right_x * rect.size.x - orb_r
	var sx := lerpf(screen_left, screen_right, tx)

	var top_y := _ceiling_y if (_has_ceiling and _ceiling_y > 0.0) else 0.06
	var min_ny := top_y + norm_r
	var max_ny := _floor_y - norm_r
	var ty := clampf((ny - min_ny) / maxf(max_ny - min_ny, 0.001), 0.0, 1.0)
	var screen_top := rect.position.y + top_y * rect.size.y + orb_r
	var screen_bottom := rect.position.y + _floor_y * rect.size.y - orb_r
	var sy := lerpf(screen_top, screen_bottom, ty)

	return Vector2(sx, sy)


func _vapor_orb_color(hue: float) -> Color:
	var palette: Array[Color] = [
		Color(0.0, 0.96, 1.0, 1.0),   # Electric cyan
		Color(1.0, 0.18, 0.59, 1.0),  # Hot magenta
		Color(1.0, 0.72, 0.30, 1.0),  # Sunset coral-gold
		Color(0.72, 0.42, 1.0, 1.0),  # Neon lavender
		Color(0.18, 1.0, 0.78, 1.0),  # Mint aqua
	]
	var count := palette.size()
	var scaled := wrapf(hue, 0.0, 1.0) * float(count)
	var idx := int(floorf(scaled)) % count
	var next_idx := (idx + 1) % count
	var frac := scaled - floorf(scaled)
	return palette[idx].lerp(palette[next_idx], frac)


func _draw() -> void:
	var rect := get_chamber_rect()
	var min_dim := minf(rect.size.x, rect.size.y)

	# 1. Faint vertical vaporwave spatial guide lines
	_draw_spatial_guides(rect)

	# 2. Enclosed Force Box subtle interior tint & side walls (when unlocked)
	if _has_side_walls:
		_draw_side_walls(rect)

	# 3. Ceiling barrier (when unlocked)
	if _has_ceiling and _ceiling_y > 0.0:
		_draw_ceiling_barrier(rect)

	# 4. Floor bar OR Cosmic Trampoline underneath
	if _trampoline_level == 0:
		_draw_floor_bar(rect)
	else:
		_draw_cosmic_trampoline(rect)

	# 5. Harmonic bounce ripples (hot-pink + electric-cyan concentric rings)
	for r in _ripples:
		var t := clampf(float(r["age"]) / float(r["duration"]), 0.0, 1.0)
		var ease_t := 1.0 - pow(1.0 - t, 2.4)
		var center := _to_screen(rect, float(r["x"]), float(r["y"]))
		var orb_col := _vapor_orb_color(float(r["hue"]))
		var outer_col := Color(1.0, 0.18, 0.59, 1.0).lerp(orb_col, 0.35)
		var inner_col := Color(0.0, 0.96, 1.0, 1.0)
		var rad1 := min_dim * float(r["max_radius"]) * (0.25 + 0.75 * ease_t)
		var alpha1 := (1.0 - t) * 0.60
		draw_arc(center, rad1, 0.0, TAU, 32, Color(outer_col.r, outer_col.g, outer_col.b, alpha1), 2.2, true)

		if t > 0.12:
			var t2 := clampf((t - 0.12) / 0.88, 0.0, 1.0)
			var rad2 := min_dim * float(r["max_radius"]) * 0.68 * t2
			var alpha2 := (1.0 - t2) * 0.42
			draw_arc(center, rad2, 0.0, TAU, 28, Color(inner_col.r, inner_col.g, inner_col.b, alpha2), 1.6, true)

	# 6. Tap shockwaves (hot-pink + electric-cyan concentric rings)
	for sw in _shockwaves:
		var t := clampf(float(sw["age"]) / float(sw["duration"]), 0.0, 1.0)
		var ease_t := 1.0 - pow(1.0 - t, 3.0)
		var center := _to_screen(rect, float(sw["x"]), float(sw["y"]))
		var target_r := min_dim * float(sw["radius"])
		var r_outer := target_r * ease_t
		var r_inner := target_r * 0.72 * clampf(t * 1.15, 0.0, 1.0)

		var cyan := Color(0.0, 0.96, 1.0, (1.0 - t) * 0.78)
		var hot_pink := Color(1.0, 0.18, 0.59, (1.0 - t) * 0.62)
		var halo := Color(1.0, 0.24, 0.68, (1.0 - t) * 0.16)

		draw_arc(center, r_outer, 0.0, TAU, 48, halo, 10.0, true)
		draw_arc(center, r_outer, 0.0, TAU, 48, cyan, 3.0, true)
		draw_arc(center, r_inner, 0.0, TAU, 44, hot_pink, 2.2, true)

	# 7. Tapered orb motion trails with subtle hot-pink/cyan synth glow
	for b in _balls:
		var ball_id: int = int(b.get("id", 0))
		if not _trails.has(ball_id):
			continue
		var trail: Array = _trails[ball_id]
		if trail.size() < 2:
			continue
		var hue := float(b.get("hue", 0.55))
		var norm_r := float(b.get("radius", 0.032))
		var orb_r := maxf(6.0, norm_r * min_dim)
		var base_col := _vapor_orb_color(hue)
		var synth_tint := Color(1.0, 0.22, 0.64, 1.0) if int(ball_id) % 2 == 0 else Color(0.0, 0.96, 1.0, 1.0)
		var count := trail.size()
		for i in range(count - 1):
			var frac := float(i + 1) / float(count)
			var t0: Vector2 = trail[i]
			var t1: Vector2 = trail[i + 1]
			var p0 := _ball_to_screen(rect, t0.x, t0.y, norm_r, orb_r)
			var p1 := _ball_to_screen(rect, t1.x, t1.y, norm_r, orb_r)
			var seg_col := synth_tint.lerp(base_col, frac)
			var width := maxf(1.4, orb_r * 1.15 * frac * frac)
			var alpha := 0.42 * frac * frac
			draw_line(p0, p1, Color(seg_col.r, seg_col.g, seg_col.b, alpha), width, true)

	# 8. Glowing vaporwave cosmic orbs
	for b in _balls:
		var norm_r := float(b.get("radius", 0.032))
		var orb_r := maxf(6.0, norm_r * min_dim)
		var center := _ball_to_screen(rect, float(b.get("x", 0.5)), float(b.get("y", 0.5)), norm_r, orb_r)
		var hue := float(b.get("hue", 0.55))
		var boost := clampf(float(b.get("boost", 0.0)), 0.0, 2.0)
		var flash := clampf(float(b.get("flash", 0.0)), 0.0, 1.0)

		var glow_col := _vapor_orb_color(hue)
		var outer_r := orb_r * (2.6 + 0.55 * flash + 0.35 * minf(boost, 1.0))
		var mid_r := orb_r * (1.45 + 0.25 * flash)

		# Soft outer bloom halo
		draw_circle(center, outer_r, Color(glow_col.r, glow_col.g, glow_col.b, 0.15 + 0.12 * flash))
		# Mid saturated neon glow
		draw_circle(center, mid_r, Color(glow_col.r, glow_col.g, glow_col.b, 0.40 + 0.22 * flash))
		# Main orb body
		draw_circle(center, orb_r, glow_col)
		# Crisp white-hot core
		draw_circle(center, orb_r * 0.56, Color(0.98, 0.99, 1.0, 0.96))

		# Extra crisp flash / boost ring
		if flash > 0.05 or boost > 0.05:
			var ring_alpha := clampf(flash * 0.85 + minf(boost, 1.0) * 0.45, 0.0, 0.92)
			var ring_col := Color(0.86, 0.98, 1.0, ring_alpha)
			draw_arc(center, orb_r * (1.55 + 0.45 * flash), 0.0, TAU, 28, ring_col, 2.0, true)

	# 9. Floating +Energy micro-popups & initial tap prompt
	var font := get_theme_default_font()
	if font != null:
		var popup_font_size := clampi(int(round(min_dim * 0.034)), 15, 26)
		for p in _popups:
			var t := clampf(float(p["age"]) / float(p["duration"]), 0.0, 1.0)
			var alpha := 1.0 - pow(t, 1.6)
			var lift := rect.size.y * 0.055 * t
			var pos := _to_screen(rect, float(p["x"]), float(p["y"])) + Vector2(0.0, -lift)
			var col: Color = p["color"]
			var text: String = p["text"]
			var text_size := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, popup_font_size)
			var draw_pos := pos - Vector2(text_size.x * 0.5, 0.0)
			draw_string(
				font,
				draw_pos + Vector2(0.0, 1.5),
				text,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				popup_font_size,
				Color(0.06, 0.01, 0.14, alpha * 0.72)
			)
			draw_string(
				font,
				draw_pos,
				text,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				popup_font_size,
				Color(col.r, col.g, col.b, alpha)
			)

		# Subtle tap hint above floor before first tap
		if _hint_alpha > 0.01:
			var pulse := 0.78 + 0.22 * sin(_elapsed * 2.6)
			var hint_text := "T A P   T O   B O U N C E"
			var hint_size := clampi(int(round(min_dim * 0.028)), 13, 21)
			var str_w := font.get_string_size(hint_text, HORIZONTAL_ALIGNMENT_CENTER, -1, hint_size).x
			var floor_screen_y := rect.position.y + _floor_y * rect.size.y
			var hint_pos := Vector2(
				rect.position.x + (rect.size.x - str_w) * 0.5,
				floor_screen_y - maxf(68.0, rect.size.y * 0.075)
			)
			draw_string(
				font,
				hint_pos + Vector2(0.0, 1.5),
				hint_text,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				hint_size,
				Color(1.0, 0.18, 0.62, _hint_alpha * pulse * 0.35)
			)
			draw_string(
				font,
				hint_pos,
				hint_text,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				hint_size,
				Color(0.66, 0.96, 1.0, _hint_alpha * pulse)
			)


func _draw_spatial_guides(rect: Rect2) -> void:
	var guide_col := Color(1.0, 0.28, 0.72, 0.045)
	var columns: Array[float] = [0.25, 0.50, 0.75]
	for nx in columns:
		var x := rect.position.x + nx * rect.size.x
		draw_line(
			Vector2(x, rect.position.y + rect.size.y * 0.04),
			Vector2(x, rect.position.y + rect.size.y * 0.94),
			guide_col,
			1.0
		)
	# Faint cyan alignment traces along Force Box rails
	var rails: Array[float] = [_box_left_x, _box_right_x]
	for bx in rails:
		var x := rect.position.x + bx * rect.size.x
		draw_line(
			Vector2(x, rect.position.y + rect.size.y * 0.08),
			Vector2(x, rect.position.y + rect.size.y * 0.92),
			Color(0.0, 0.96, 1.0, 0.035),
			1.0
		)


func _draw_floor_bar(rect: Rect2) -> void:
	var p0 := _to_screen(rect, _box_left_x, _floor_y)
	var p1 := _to_screen(rect, _box_right_x, _floor_y)
	var impact := _wall_glow[3]
	var impact_col := _vapor_orb_color(_wall_hue[3])

	# Soft magenta glow band below the floor
	var below_rect := Rect2(p0, Vector2(p1.x - p0.x, maxf(16.0, rect.size.y * 0.025)))
	draw_rect(below_rect, Color(1.0, 0.18, 0.59, 0.10 + 0.16 * impact), true)

	# Multi-layer neon hot-pink laser floor beam
	draw_line(p0, p1, Color(1.0, 0.18, 0.59, 0.24 + 0.28 * impact), 16.0, true)
	draw_line(p0, p1, Color(1.0, 0.42, 0.78, 0.58 + 0.32 * impact), 7.0, true)
	draw_line(p0, p1, Color(1.0, 0.88, 0.96, 0.90 + 0.10 * impact), 2.5, true)

	if impact > 0.01:
		draw_line(p0, p1, Color(impact_col.r, impact_col.g, impact_col.b, impact * 0.55), 11.0, true)

	# Cyan end-ticks
	for cap in [p0, p1]:
		draw_line(cap + Vector2(0.0, -7.0), cap + Vector2(0.0, 7.0), Color(0.0, 0.96, 1.0, 0.85 + 0.15 * impact), 2.5, true)
		draw_circle(cap, 6.0, Color(0.0, 0.96, 1.0, 0.35 + 0.40 * impact))
		draw_circle(cap, 3.0, Color(0.92, 0.99, 1.0, 0.95))


func _draw_cosmic_trampoline(rect: Rect2) -> void:
	var left_top := _to_screen(rect, _box_left_x, _floor_y)
	var right_top := _to_screen(rect, _box_right_x, _floor_y)
	var left_base := _to_screen(rect, _box_left_x, _floor_y + 0.06)
	var right_base := _to_screen(rect, _box_right_x, _floor_y + 0.06)
	var impact := _wall_glow[3]

	# Elastic deflection scaled by height (up to ~52px peak sag at standard portrait size)
	var max_sag_px := 52.0 * (rect.size.y / 1150.0)
	var sag_px := clampf(_trampoline_flex, -0.35, 1.25) * max_sag_px
	var span := maxf(0.05, _box_right_x - _box_left_x)
	var hit_u := clampf((_trampoline_hit_x - _box_left_x) / span, 0.15, 0.85)
	var ctrl := Vector2(
		lerpf(left_top.x, right_top.x, hit_u),
		left_top.y + sag_px * 2.0
	)

	# Sample 24-segment quadratic Bezier plasma curve
	var curve_pts := PackedVector2Array()
	for i in range(TRAMPOLINE_SEGMENTS + 1):
		var t := float(i) / float(TRAMPOLINE_SEGMENTS)
		var omt := 1.0 - t
		var pt := (omt * omt) * left_top + (2.0 * omt * t) * ctrl + (t * t) * right_top
		curve_pts.append(pt)

	# Magenta-to-cyan translucent energy wave fill under the deflected curve
	var poly := PackedVector2Array()
	var poly_colors := PackedColorArray()
	var sheen_alpha := 0.12 + 0.18 * impact + 0.08 * clampf(absf(_trampoline_flex), 0.0, 1.0)
	var top_fill := Color(1.0, 0.18, 0.59, sheen_alpha)
	var bot_fill := Color(0.0, 0.96, 1.0, sheen_alpha * 0.45)
	for pt in curve_pts:
		poly.append(pt)
		poly_colors.append(top_fill)
	poly.append(right_base)
	poly_colors.append(bot_fill)
	poly.append(left_base)
	poly_colors.append(bot_fill)
	draw_polygon(poly, poly_colors)

	# Glowing hot-magenta anchor posts & spring coil rings at box_left_x and box_right_x
	var legs := [
		[left_top, left_base],
		[right_top, right_base],
	]
	for leg in legs:
		var a: Vector2 = leg[0]
		var b: Vector2 = leg[1]
		draw_line(a, b, Color(1.0, 0.24, 0.68, 0.34 + 0.34 * impact), 11.0, true)
		draw_line(a, b, Color(1.0, 0.56, 0.84, 0.90), 3.0, true)
		for ring_frac in [0.28, 0.52, 0.76]:
			var ring_y := lerpf(a.y, b.y, ring_frac)
			draw_line(Vector2(a.x - 6.0, ring_y), Vector2(a.x + 6.0, ring_y), Color(1.0, 0.24, 0.68, 0.88), 2.2, true)
		draw_circle(a, 7.5, Color(0.0, 0.96, 1.0, 0.48 + 0.38 * impact))
		draw_circle(a, 3.5, Color(0.95, 0.99, 1.0, 0.98))
		draw_circle(b, 5.5, Color(1.0, 0.24, 0.68, 0.78))

	# Multi-layer glowing plasma band (hot-pink/violet halo -> electric-cyan mid -> white-cyan core)
	var halo_col := Color(1.0, 0.18, 0.64, 0.28 + 0.34 * impact)
	var mid_col := Color(0.0, 0.96, 1.0, 0.64 + 0.30 * impact)
	var core_col := Color(0.90, 0.99, 1.0, 0.94 + 0.06 * impact)

	draw_polyline(curve_pts, halo_col, 18.0, true)
	draw_polyline(curve_pts, mid_col, 7.5, true)
	draw_polyline(curve_pts, core_col, 2.8, true)


func _draw_ceiling_barrier(rect: Rect2) -> void:
	var p0 := _to_screen(rect, _box_left_x, _ceiling_y)
	var p1 := _to_screen(rect, _box_right_x, _ceiling_y)
	var impact := _wall_glow[2]
	var impact_col := _vapor_orb_color(_wall_hue[2])

	draw_line(p0, p1, Color(1.0, 0.18, 0.59, 0.24 + 0.34 * impact), 16.0, true)
	draw_line(p0, p1, Color(1.0, 0.68, 0.34, 0.56 + 0.32 * impact), 6.5, true)
	draw_line(p0, p1, Color(1.0, 0.94, 0.90, 0.90 + 0.10 * impact), 2.4, true)

	if impact > 0.01:
		draw_line(p0, p1, Color(impact_col.r, impact_col.g, impact_col.b, impact * 0.55), 11.0, true)

	for cap in [p0, p1]:
		draw_circle(cap, 7.5, Color(0.0, 0.96, 1.0, 0.48 + 0.42 * impact))
		draw_circle(cap, 3.2, Color(0.95, 0.99, 1.0, 0.98))


func _draw_side_walls(rect: Rect2) -> void:
	var top_y := _ceiling_y if (_has_ceiling and _ceiling_y > 0.0) else 0.08
	var tl := _to_screen(rect, _box_left_x, top_y)
	var tr := _to_screen(rect, _box_right_x, top_y)
	var bl := _to_screen(rect, _box_left_x, _floor_y)
	var br := _to_screen(rect, _box_right_x, _floor_y)

	# Subtle deep-violet glass interior wash inside the enclosed Force Box
	var box_rect := Rect2(tl, Vector2(tr.x - tl.x, bl.y - tl.y))
	draw_rect(box_rect, Color(0.28, 0.08, 0.45, 0.09), true)

	# Wall index 0 = Left, 1 = Right (electric-cyan neon rails)
	var walls := [
		[tl, bl, _wall_glow[0], _wall_hue[0]],
		[tr, br, _wall_glow[1], _wall_hue[1]],
	]
	for w in walls:
		var a: Vector2 = w[0]
		var b: Vector2 = w[1]
		var glow: float = w[2]
		var hue: float = w[3]
		draw_line(a, b, Color(0.0, 0.96, 1.0, 0.18 + 0.34 * glow), 14.0, true)
		draw_line(a, b, Color(0.24, 0.96, 1.0, 0.54 + 0.34 * glow), 5.5, true)
		draw_line(a, b, Color(0.90, 0.99, 1.0, 0.88 + 0.12 * glow), 2.2, true)
		if glow > 0.01:
			var col := _vapor_orb_color(hue)
			draw_line(a, b, Color(col.r, col.g, col.b, glow * 0.55), 10.0, true)

	# Hot-pink corner energy diamonds
	for node_pos in [tl, tr, bl, br]:
		var d_outer := PackedVector2Array([
			node_pos + Vector2(0.0, -8.5),
			node_pos + Vector2(8.5, 0.0),
			node_pos + Vector2(0.0, 8.5),
			node_pos + Vector2(-8.5, 0.0),
		])
		draw_colored_polygon(d_outer, Color(1.0, 0.18, 0.59, 0.88))
		var d_inner := PackedVector2Array([
			node_pos + Vector2(0.0, -4.0),
			node_pos + Vector2(4.0, 0.0),
			node_pos + Vector2(0.0, 4.0),
			node_pos + Vector2(-4.0, 0.0),
		])
		draw_colored_polygon(d_inner, Color(1.0, 0.88, 0.96, 0.98))

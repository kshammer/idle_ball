class_name ArenaView
extends Control

signal playfield_tapped()
signal comet_tapped()

const UIStyle := preload("res://scripts/ui_style.gd")
const PLAYFIELD_PAD_X := 16.0
const PLAYFIELD_PAD_Y := 10.0
const MAX_TRAIL_POINTS := 24
const MAX_THRUSTER_RINGS := 24
const MAX_LANDING_RIPPLES := 16
const MAX_PEAK_BANNERS := 10
const MAX_POPUPS := 24
const TRAMPOLINE_SEGMENTS := 24
const TRAMPOLINE_SAG_PX := 58.0
const INITIAL_VIEW_SPAN_M := 20.0
# Calm Sky-Follow Camera: follows the orb smoothly up into the sky (leaving the ground
# behind so rings/gates scroll past without compressing the middle) while locking
# _view_span_m per climb tier (~2.4 screens per arc) so zoom NEVER pumps on bounces.
const CAM_TARGET_FRAC := 0.50
const CAM_TOP_MARGIN_FRAC := 0.80
const CAM_BOT_MARGIN_FRAC := 0.16
const CAM_FOLLOW_RATE := 9.0
const FOLLOW_SCREENS_PER_ARC := 1.75
const BREAKOUT_SCREENS_LIMIT := 3.0
const SPAN_TWEEN_SECS := 1.4
const SPAN_LOW_ARCS_BEFORE_ZOOM_IN := 3
const CALM_IDLE_SECS := 20.0
const ZONE_GATE_THRESHOLDS := [
	{"alt": 50.0, "label": "▲ SUNSET CLOUDLINE • 50m", "color": Color(0.96, 0.72, 0.78, 1.0)},
	{"alt": 250.0, "label": "▲ VIOLET STRATOSPHERE • 250m", "color": Color(0.78, 0.64, 0.98, 1.0)},
	{"alt": 1000.0, "label": "▲ LOW SYNTH ORBIT • 1km", "color": Color(0.50, 0.88, 0.96, 1.0)},
	{"alt": 10000.0, "label": "▲ LUNAR HORIZON • 10km", "color": Color(0.96, 0.86, 0.62, 1.0)},
	{"alt": 100000.0, "label": "▲ DEEP NEBULA • 100km", "color": Color(0.88, 0.58, 0.94, 1.0)},
	{"alt": 1000000.0, "label": "▲ SOLAR DRIFT • 1Mm", "color": Color(0.98, 0.78, 0.50, 1.0)},
	{"alt": 100000000.0, "label": "▲ ASTRAL WARP • 100Mm", "color": Color(0.56, 0.94, 0.88, 1.0)},
	{"alt": 10000000000.0, "label": "▲ INFINITE VAPOR • 10Gm", "color": Color(0.98, 0.90, 0.66, 1.0)},
]
const AURORA_UPDRAFT_BANDS := [
	[38.0, 54.0],
	[175.0, 225.0],
	[680.0, 850.0],
	[4200.0, 5400.0],
	[42000.0, 56000.0],
	[450000.0, 620000.0],
]

# Camera & sky state (ground-anchored steady-window adaptive envelope — zero bounce pumping!)
var _camera_alt_m: float = 0.0
var _view_span_m: float = INITIAL_VIEW_SPAN_M
var _envelope_alt_m: float = INITIAL_VIEW_SPAN_M
var _low_arc_hold_secs: float = 0.0
var _current_arc_peak_m: float = 0.0
var _recent_peak_m: float = 0.0
var _span_from: float = INITIAL_VIEW_SPAN_M
var _span_to: float = INITIAL_VIEW_SPAN_M
var _span_tween_t: float = 1.0
var _low_arc_count: int = 0
var _contact_vis: float = 0.0
var _flex_vis: float = 0.0
var _squash_vis: float = 1.0
var _idle_secs: float = 0.0
var _calm: float = 0.0
var _parallax_scroll: float = 0.0
var _elapsed: float = 0.0
var _reduced_motion: bool = false

# Cached simulation state from HUD snapshot
var _altitude: float = 0.0
var _velocity_y: float = 0.0
var _charge: float = 4.0
var _max_charge: int = 4
var _best_altitude: float = 0.0
var _run_best_altitude: float = 0.0
var _best_altitude_text: String = "0.0m"
var _run_best_altitude_text: String = "0.0m"
var _flash: float = 0.0
var _boost: float = 0.0
var _trampoline_level: int = 0
var _trampoline_flex: float = 0.0
var _trampoline_contact: float = 0.0
var _trampoline_perfect_window: bool = false
var _trampoline_impact_eta: float = -1.0
var _squash_x: float = 1.0
var _rocket_burn_remaining: float = 0.0
var _rocket_burn_duration: float = 0.0
var _stage_two_active: bool = false
var _stage_three_active: bool = false
var _meteor_intensity: float = 0.0
var _booster_rocket_level: int = 0
var _orbital_drones_level: int = 0
var _echo_orb_level: int = 0
var _comet_active: bool = false
var _comet_progress: float = 0.0
var _comet_y_frac: float = 0.30
var _comet_left_to_right: bool = true
var _comet_reward_key: String = ""
var _comet_screen_pos: Vector2 = Vector2(-999.0, -999.0)
var _active_challenge_key: String = ""
var _active_challenge_name: String = ""
var _active_challenge_target_text: String = ""
var _active_orb_skin_key: String = "vapor_pulse"
var _active_trail_style_key: String = "silk_ribbon"
var _perfect_bounces_total: int = 0
var _in_updraft: bool = false
var _sky_rings: Array = []

# World-anchored effects
var _trail_alts: Array[Dictionary] = []
var _thruster_rings: Array[Dictionary] = []
var _landing_ripples: Array[Dictionary] = []
var _ring_bursts: Array[Dictionary] = []
var _comet_bursts: Array[Dictionary] = []
var _zone_halos: Array[Dictionary] = []
var _peak_banners: Array[Dictionary] = []
var _popups: Array[Dictionary] = []
var _toast_queue: Array[Dictionary] = []
var _zone_toast: Dictionary = {}

# Feedback flashes & initial prompt
var _floor_impact_glow: float = 0.0
var _empty_charge_flash: float = 0.0
var _charge_refill_flash: float = 0.0
var _hint_alpha: float = 0.80
var _has_tapped: bool = false

# Reusable StyleBoxFlat for crisp rounded charge bar cells & toast banner
var _bar_bg_style: StyleBoxFlat
var _cell_style: StyleBoxFlat
var _toast_style: StyleBoxFlat


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	clip_contents = true
	_init_bar_styles()


func _init_bar_styles() -> void:
	_bar_bg_style = StyleBoxFlat.new()
	_bar_bg_style.set_corner_radius_all(12)
	_bar_bg_style.set_border_width_all(2)

	_cell_style = StyleBoxFlat.new()
	_cell_style.set_corner_radius_all(7)
	_cell_style.set_border_width_all(1)

	_toast_style = StyleBoxFlat.new()
	_toast_style.set_corner_radius_all(20)
	_toast_style.set_border_width_all(2)


func get_playfield_rect() -> Rect2:
	var avail_w := maxf(40.0, size.x - PLAYFIELD_PAD_X * 2.0)
	var avail_h := maxf(40.0, size.y - PLAYFIELD_PAD_Y * 2.0)
	return Rect2(Vector2(PLAYFIELD_PAD_X, PLAYFIELD_PAD_Y), Vector2(avail_w, avail_h))


func get_camera_altitude() -> float:
	return _camera_alt_m


func get_camera_screen_offset() -> float:
	return _camera_alt_m / maxf(_view_span_m, 1.0)


func get_parallax_scroll() -> float:
	return _parallax_scroll


func get_view_span() -> float:
	return _view_span_m


func set_reduced_motion(enabled: bool) -> void:
	_reduced_motion = enabled
	queue_redraw()


func is_reduced_motion() -> bool:
	return _reduced_motion


func get_orb_screen_y() -> float:
	var rect := get_playfield_rect()
	var min_dim := minf(rect.size.x, rect.size.y)
	var orb_r := clampf(min_dim * 0.040, 16.0, 34.0)
	var contact_sag_px := clampf(_contact_vis, 0.0, 1.70) * TRAMPOLINE_SAG_PX
	var sx := _squash_vis
	var sy := 1.0 / sx
	return _alt_to_y(rect, _altitude) + contact_sag_px - orb_r * sy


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

	var rect := get_playfield_rect()
	if not rect.has_point(tap_pos):
		return

	if _comet_active:
		_comet_screen_pos = _compute_comet_pos(rect, _comet_progress)
		if tap_pos.distance_to(_comet_screen_pos) <= 80.0:
			comet_tapped.emit()
			accept_event()
			return

	_has_tapped = true
	_idle_secs = 0.0
	playfield_tapped.emit()
	accept_event()


func update_state(hud: Dictionary, dt: float, sky_rings: Array = []) -> void:
	_elapsed += dt
	if not sky_rings.is_empty():
		_sky_rings = sky_rings

	if not hud.is_empty():
		_altitude = float(hud.get("altitude", 0.0))
		_velocity_y = float(hud.get("velocity_y", 0.0))
		_charge = float(hud.get("charge", 4.0))
		_max_charge = maxi(1, int(hud.get("max_charge", 4)))
		_best_altitude = float(hud.get("best_altitude", 0.0))
		_run_best_altitude = float(hud.get("run_best_altitude", _best_altitude))
		_best_altitude_text = String(hud.get("best_altitude_formatted", "0.0m"))
		_run_best_altitude_text = String(hud.get("run_best_altitude_formatted", _best_altitude_text))
		_flash = clampf(float(hud.get("flash", 0.0)), 0.0, 1.0)
		_boost = clampf(float(hud.get("boost", 0.0)), 0.0, 2.0)
		_trampoline_level = int(hud.get("trampoline_level", 0))
		_trampoline_flex = float(hud.get("trampoline_flex", 0.0))
		_trampoline_contact = float(hud.get("trampoline_contact", 0.0))
		_trampoline_perfect_window = bool(hud.get("trampoline_perfect_window", false))
		_trampoline_impact_eta = float(hud.get("trampoline_impact_eta", -1.0))
		_squash_x = float(hud.get("squash_x", 1.0))
		_rocket_burn_remaining = float(hud.get("rocket_burn_remaining", 0.0))
		_rocket_burn_duration = float(hud.get("rocket_burn_duration", 0.0))
		_stage_two_active = bool(hud.get("stage_two_active", false))
		_stage_three_active = bool(hud.get("stage_three_active", false))
		_meteor_intensity = clampf(float(hud.get("meteor_intensity", 0.0)), 0.0, 1.0)
		_booster_rocket_level = int(hud.get("booster_rocket_level", 0))
		_orbital_drones_level = int(hud.get("orbital_drones_level", 0))
		_echo_orb_level = int(hud.get("echo_orb_level", 0))
		_comet_active = bool(hud.get("comet_active", false))
		_comet_progress = clampf(float(hud.get("comet_progress", 0.0)), 0.0, 1.0)
		_comet_y_frac = clampf(float(hud.get("comet_y_frac", 0.30)), 0.12, 0.56)
		_comet_left_to_right = bool(hud.get("comet_left_to_right", true))
		_comet_reward_key = String(hud.get("comet_reward_key", ""))
		_active_challenge_key = String(hud.get("active_challenge_key", ""))
		_active_challenge_name = String(hud.get("active_challenge_name", ""))
		_active_challenge_target_text = String(hud.get("active_challenge_target_formatted", ""))
		_active_orb_skin_key = String(hud.get("active_orb_skin_key", "vapor_pulse"))
		_active_trail_style_key = String(hud.get("active_trail_style_key", "silk_ribbon"))
		_perfect_bounces_total = int(hud.get("perfect_bounces_total", 0))
		_in_updraft = bool(hud.get("in_updraft", false))
		if _comet_active:
			_comet_screen_pos = _compute_comet_pos(get_playfield_rect(), _comet_progress)

	if dt > 0.0:
		# Calm Sky-Follow Camera: _view_span_m stays locked during each arc (zero zoom
		# pumping or middle compression!), while _camera_alt_m glides up with the orb.
		_current_arc_peak_m = maxf(_current_arc_peak_m, _altitude)
		if _altitude <= 0.05 and _current_arc_peak_m > 0.5:
			_recent_peak_m = _current_arc_peak_m
			_current_arc_peak_m = 0.0
			var desired_span := maxf(INITIAL_VIEW_SPAN_M, _recent_peak_m / FOLLOW_SCREENS_PER_ARC)
			if desired_span > _span_to * 1.15:
				_start_span_tween(desired_span)
				_low_arc_count = 0
			elif desired_span < _span_to * 0.45:
				_low_arc_count += 1
				if _low_arc_count >= SPAN_LOW_ARCS_BEFORE_ZOOM_IN:
					_start_span_tween(desired_span)
					_low_arc_count = 0
			else:
				_low_arc_count = 0

		_update_sky_follow_camera(dt)

		# Coupled 1:1 elastic trampoline stretch (the Rust physics contact already uses a
		# smooth 85-148ms speed-scaled half-sine + damped spring ring-out so the band stays
		# glued to the orb without jarring jolts).
		_contact_vis = _trampoline_contact
		_flex_vis = _trampoline_flex
		var squash_target := clampf(_squash_x, 0.86, 1.18)
		if _reduced_motion:
			squash_target = clampf(_squash_x, 0.92, 1.10)
		_squash_vis = lerpf(_squash_vis, squash_target, 1.0 - exp(-14.0 * dt))

		# Idle Calm: after CALM_IDLE_SECS without a tap, ease decorative motion & glow down.
		_idle_secs += dt
		var calm_target := 1.0 if _idle_secs >= CALM_IDLE_SECS else 0.0
		_calm = move_toward(_calm, calm_target, dt / (3.0 if calm_target > _calm else 0.6))

		# Keep background stars stationary so foreground motion never conflicts with the static sun/horizon
		_parallax_scroll = 0.0

		if _has_tapped and _hint_alpha > 0.0:
			_hint_alpha = maxf(0.0, _hint_alpha - dt * 2.0)

		_floor_impact_glow = maxf(0.0, _floor_impact_glow - dt * 2.0)
		_empty_charge_flash = maxf(0.0, _empty_charge_flash - dt * 2.0)
		_charge_refill_flash = maxf(0.0, _charge_refill_flash - dt * 1.8)

		var sx := _squash_vis
		var sy := 1.0 / sx
		var contact_sag_px := clampf(_contact_vis, 0.0, 1.70) * TRAMPOLINE_SAG_PX
		_trail_alts.append({
			"alt": _altitude,
			"sag_px": contact_sag_px,
			"sy": sy,
		})
		if _trail_alts.size() > MAX_TRAIL_POINTS:
			_trail_alts.pop_front()

		_advance_effects(dt)

	queue_redraw()


func _start_span_tween(target: float) -> void:
	_span_from = _view_span_m
	_span_to = maxf(INITIAL_VIEW_SPAN_M, target)
	_span_tween_t = 0.0


func _update_sky_follow_camera(dt: float) -> void:
	# Only widen scale mid-flight on a huge breakout climb (>3.8 screens) so scroll speed
	# stays calm and readable; NEVER shrink _view_span_m while airborne (zero zoom-pumping!).
	if _altitude > _span_to * BREAKOUT_SCREENS_LIMIT:
		var breakout_span := maxf(INITIAL_VIEW_SPAN_M, _altitude / 3.0)
		if _span_tween_t >= 1.0 or breakout_span > _span_to * 1.4:
			_start_span_tween(breakout_span)
			_low_arc_count = 0

	if _span_tween_t < 1.0:
		_span_tween_t = minf(1.0, _span_tween_t + dt / SPAN_TWEEN_SECS)
		var s := _span_tween_t * _span_tween_t * _span_tween_t * (_span_tween_t * (_span_tween_t * 6.0 - 15.0) + 10.0)
		_view_span_m = exp(lerpf(log(maxf(_span_from, 1.0)), log(maxf(_span_to, 1.0)), s))
	else:
		_view_span_m = _span_to
	_envelope_alt_m = _view_span_m

	# Smoothly glide the camera upward with the orb once it passes ~52% playfield height,
	# keeping the orb comfortably centered while rings/gates scroll cleanly past.
	var target_cam := maxf(0.0, _altitude - CAM_TARGET_FRAC * _view_span_m)
	var cam_blend := 1.0 - exp(-CAM_FOLLOW_RATE * dt)
	_camera_alt_m = lerpf(_camera_alt_m, target_cam, cam_blend)

	var min_cam := maxf(0.0, _altitude - CAM_TOP_MARGIN_FRAC * _view_span_m)
	var max_cam := maxf(0.0, _altitude - CAM_BOT_MARGIN_FRAC * _view_span_m)
	_camera_alt_m = clampf(_camera_alt_m, min_cam, max_cam)


func add_pulse(pulse: Dictionary) -> void:
	if pulse.is_empty():
		return

	if not bool(pulse.get("succeeded", false)):
		_empty_charge_flash = 0.65
		return

	var is_auto := bool(pulse.get("is_auto", false))
	if not is_auto:
		_has_tapped = true
		_idle_secs = 0.0

	# Pre-impact buffer arm returns succeeded=true with energy_gained=0.0; wait for impact pulse
	if float(pulse.get("energy_gained", 0.0)) <= 0.0:
		return

	var alt := float(pulse.get("altitude", _altitude))
	if _thruster_rings.size() >= MAX_THRUSTER_RINGS:
		_thruster_rings.pop_front()
	_thruster_rings.append({
		"altitude": alt,
		"is_auto": is_auto,
		"age": 0.0,
		"duration": 0.52,
	})

	var energy_label := String(pulse.get("energy_label", ""))
	var is_perfect := bool(pulse.get("is_perfect", false))
	# One combined popup per pulse (less floating text clutter).
	if is_perfect:
		var ptxt := "★ PERFECT ×2  %s" % energy_label if not energy_label.is_empty() else "★ PERFECT ×2"
		_spawn_popup(alt, ptxt, Color(0.98, 0.86, 0.54, 1.0), 1.0, 0.0, 1.08)
	elif not energy_label.is_empty():
		var col := Color(0.76, 0.62, 0.96, 1.0) if is_auto else Color(0.48, 0.88, 0.94, 1.0)
		_spawn_popup(alt, energy_label, col, 0.80, 24.0, 0.92)


func add_ring_collects(rings: Array) -> void:
	for ring in rings:
		var alt := float(ring.get("altitude", 0.0))
		var is_prism := bool(ring.get("is_prism", false))
		_ring_bursts.append({
			"altitude": alt,
			"is_prism": is_prism,
			"age": 0.0,
			"duration": 0.65 if is_prism else 0.55,
		})
		if _ring_bursts.size() > 12:
			_ring_bursts.pop_front()
		var energy_label := String(ring.get("energy_label", ""))
		var refilled := bool(ring.get("charge_refilled", false))
		var charge_tag := (" +2⚡" if is_prism else " +1⚡") if refilled else ""
		var prefix := "★ PRISM " if is_prism else ""
		var txt := "%s%s%s" % [prefix, energy_label, charge_tag]
		if not txt.is_empty():
			var col := Color(0.98, 0.86, 0.48, 1.0) if is_prism else Color(0.56, 0.94, 0.96, 1.0)
			_spawn_popup(alt, txt, col, 0.98 if is_prism else 0.90, -28.0, 1.15 if is_prism else 1.05)


func add_updrafts(updrafts: Array) -> void:
	for u in updrafts:
		var alt := float(u.get("altitude", _altitude))
		var energy_label := String(u.get("energy_label", ""))
		var txt := "≈ UPDRAFT %s ⚡" % energy_label if not energy_label.is_empty() else "≈ UPDRAFT"
		_spawn_popup(alt, txt, Color(0.54, 0.96, 0.84, 1.0), 1.02, 30.0, 1.08)


func add_landings(landings: Array) -> void:
	for landing in landings:
		_floor_impact_glow = 0.18
		_charge_refill_flash = 0.20

		if _landing_ripples.size() >= MAX_LANDING_RIPPLES:
			_landing_ripples.pop_front()
		_landing_ripples.append({
			"altitude": 0.0,
			"used_trampoline": bool(landing.get("used_trampoline", false)),
			"age": 0.0,
			"duration": 0.70,
		})

		# One combined landing popup instead of up to three stacked ones.
		var parts: Array[String] = []
		var energy_label := String(landing.get("energy_label", ""))
		if not energy_label.is_empty():
			parts.append(energy_label)
		var meteor_mult := float(landing.get("meteor_multiplier", 1.0))
		if meteor_mult >= 1.25:
			parts.append("SLAM %.1fx" % meteor_mult)
		var cap_pct := int(landing.get("capacitor_boost_pct", 0))
		if cap_pct >= 5:
			parts.append("SLING +%d%%" % cap_pct)
		if not parts.is_empty():
			_spawn_popup(0.0, "  •  ".join(parts), Color(1.0, 0.84, 0.42, 1.0), 1.05, 0.0, 1.0)


func add_peaks(peaks: Array) -> void:
	for peak in peaks:
		var alt := float(peak.get("altitude", 0.0))
		var alt_fmt := String(peak.get("altitude_formatted", ""))
		var is_record := bool(peak.get("is_new_record", false))
		var text := ("★ NEW RECORD %s ★" % alt_fmt) if is_record else ("PEAK %s" % alt_fmt)

		if _peak_banners.size() >= MAX_PEAK_BANNERS:
			_peak_banners.pop_front()
		_peak_banners.append({
			"altitude": alt,
			"text": text,
			"is_record": is_record,
			"screen_y": _alt_to_y(get_playfield_rect(), alt) - _orb_radius() * 1.9,
			"age": 0.0,
			"duration": 1.65 if is_record else 1.25,
		})


func add_zone_unlocks(zone_unlocks: Array) -> void:
	for u in zone_unlocks:
		var zone_name := String(u.get("zone_name", "")).to_upper()
		var mult := float(u.get("multiplier", 1.0))
		_enqueue_toast(
			"ZONE UNLOCKED • %s • %.1fx ENERGY" % [zone_name, mult],
			Color(0.96, 0.78, 0.50, 1.0)
		)
		_zone_halos.append({
			"age": 0.0,
			"duration": 1.35,
			"color": Color(0.96, 0.84, 0.58, 1.0),
		})
		if _zone_halos.size() > 3:
			_zone_halos.pop_front()


func add_bounties_ready(items: Array) -> void:
	if items.is_empty():
		return
	_enqueue_toast(
		"★ BOUNTY READY • CLAIM IN GOALS!",
		Color(0.54, 0.94, 0.84, 1.0)
	)


func add_milestone_unlocks(milestones: Array) -> void:
	for m in milestones:
		var m_name := String(m.get("name", "")).to_upper()
		var pct := int(m.get("bonus_pct", 0))
		_enqueue_toast(
			"★ MILESTONE • %s • +%d%% ENERGY" % [m_name, pct],
			Color(0.76, 0.64, 0.98, 1.0)
		)


func add_research_completions(items: Array) -> void:
	for r in items:
		var r_name := String(r.get("name", "")).to_upper()
		_enqueue_toast(
			"★ RESEARCH COMPLETE • %s" % r_name,
			Color(0.48, 0.90, 0.94, 1.0)
		)


func add_challenge_completions(items: Array) -> void:
	for c in items:
		var c_name := String(c.get("name", "")).to_upper()
		var pct := int(c.get("bonus_pct", 35))
		_enqueue_toast(
			"★ CHALLENGE CLEARED • %s • +%d%% ENERGY" % [c_name, pct],
			Color(0.56, 0.96, 0.78, 1.0)
		)


func add_comet_collect(ev: Dictionary) -> void:
	if not bool(ev.get("collected", false)):
		return
	var rect := get_playfield_rect()
	var pos := _comet_screen_pos
	if not rect.has_point(pos):
		pos = Vector2(rect.position.x + rect.size.x * 0.5, rect.position.y + rect.size.y * 0.30)
	_comet_bursts.append({
		"pos": pos,
		"age": 0.0,
		"duration": 0.75,
	})
	if _comet_bursts.size() > 6:
		_comet_bursts.pop_front()
	var label := String(ev.get("label", "★ COMET"))
	var reward_key := String(ev.get("reward_key", ""))
	var col := Color(0.98, 0.86, 0.52, 1.0)
	if reward_key == "harmonic_surge":
		col = Color(0.56, 0.96, 0.96, 1.0)
	elif reward_key == "chrono_spark":
		col = Color(0.84, 0.72, 1.0, 1.0)
	_spawn_screen_popup(pos, label, col, 1.25, 1.18)


func add_daily_claim_toast(summary: String) -> void:
	if not summary.is_empty():
		_enqueue_toast("★ " + summary.to_upper(), Color(0.98, 0.86, 0.54, 1.0))


func _enqueue_toast(text: String, accent: Color) -> void:
	var item := {
		"text": text,
		"accent": accent,
		"age": 0.0,
		"duration": 2.6,
	}
	if _zone_toast.is_empty():
		_zone_toast = item
	elif _toast_queue.size() < 6:
		_toast_queue.append(item)


func clear_effects() -> void:
	_trail_alts.clear()
	_thruster_rings.clear()
	_landing_ripples.clear()
	_ring_bursts.clear()
	_comet_bursts.clear()
	_zone_halos.clear()
	_peak_banners.clear()
	_popups.clear()
	_toast_queue.clear()
	_zone_toast.clear()
	_trampoline_contact = 0.0
	_trampoline_perfect_window = false
	_trampoline_impact_eta = -1.0
	_squash_x = 1.0
	_rocket_burn_remaining = 0.0
	_rocket_burn_duration = 0.0
	_stage_two_active = false
	_stage_three_active = false
	_meteor_intensity = 0.0
	_camera_alt_m = 0.0
	_view_span_m = INITIAL_VIEW_SPAN_M
	_envelope_alt_m = INITIAL_VIEW_SPAN_M
	_span_from = INITIAL_VIEW_SPAN_M
	_span_to = INITIAL_VIEW_SPAN_M
	_span_tween_t = 1.0
	_low_arc_count = 0
	_contact_vis = 0.0
	_flex_vis = 0.0
	_squash_vis = 1.0
	_low_arc_hold_secs = 0.0
	_current_arc_peak_m = 0.0
	_recent_peak_m = 0.0
	_parallax_scroll = 0.0
	_has_tapped = false
	_hint_alpha = 0.80
	_floor_impact_glow = 0.0
	_empty_charge_flash = 0.0
	_charge_refill_flash = 0.0
	queue_redraw()


func _advance_effects(dt: float) -> void:
	for arr in [_thruster_rings, _landing_ripples, _ring_bursts, _comet_bursts, _zone_halos, _peak_banners, _popups]:
		for i in range(arr.size() - 1, -1, -1):
			var item: Dictionary = arr[i]
			item["age"] = float(item["age"]) + dt
			if float(item["age"]) >= float(item["duration"]):
				arr.remove_at(i)
	if not _zone_toast.is_empty():
		_zone_toast["age"] = float(_zone_toast["age"]) + dt
		if float(_zone_toast["age"]) >= float(_zone_toast["duration"]):
			if not _toast_queue.is_empty():
				_zone_toast = _toast_queue.pop_front()
			else:
				_zone_toast.clear()


func _spawn_popup(
	alt_m: float,
	text: String,
	color: Color,
	duration: float,
	x_offset: float,
	scale: float
) -> void:
	# Popups are pinned to screen space at spawn so discrete zoom steps never slide them.
	var rect := get_playfield_rect()
	var spawn_y := _alt_to_y(rect, alt_m) - _orb_radius() * 1.15 + 16.0
	spawn_y = clampf(spawn_y, rect.position.y + 60.0, rect.end.y - 40.0)
	_spawn_screen_popup(Vector2(rect.position.x + rect.size.x * 0.5 + x_offset, spawn_y), text, color, duration, scale)


func _spawn_screen_popup(
	screen_pos: Vector2,
	text: String,
	color: Color,
	duration: float,
	scale: float
) -> void:
	if _popups.size() >= MAX_POPUPS:
		_popups.pop_front()
	_popups.append({
		"altitude": 0.0,
		"fixed_screen_pos": screen_pos,
		"text": text,
		"color": color,
		"age": 0.0,
		"duration": duration,
		"x_offset": 0.0,
		"scale": scale,
	})


func _orb_radius() -> float:
	var rect := get_playfield_rect()
	return clampf(minf(rect.size.x, rect.size.y) * 0.040, 16.0, 34.0)


func _ground_anchor_y(rect: Rect2) -> float:
	return rect.position.y + rect.size.y * 0.78


func _px_per_meter(rect: Rect2) -> float:
	return (rect.size.y * 0.68) / maxf(_view_span_m, 1.0)


func _alt_to_y(rect: Rect2, alt_m: float) -> float:
	return _ground_anchor_y(rect) - (alt_m - _camera_alt_m) * _px_per_meter(rect)


func _y_to_alt(rect: Rect2, screen_y: float) -> float:
	return _camera_alt_m + (_ground_anchor_y(rect) - screen_y) / _px_per_meter(rect)


func _compute_nested_ruler_tiers(span: float) -> Dictionary:
	# Strictly nested 1, 5, 10, 50, 100, 500... ladder so major ticks are always exact
	# multiples of minor ticks and intermediate ticks cross-fade seamlessly with zero popping.
	var ideal := maxf(span / 4.5, 1.0)
	var exp10 := floorf(log(ideal) / log(10.0))
	var dec := pow(10.0, exp10)
	var norm := ideal / dec
	var minor_step: float
	var major_step: float
	if norm < 5.0:
		minor_step = dec
		major_step = dec * 5.0
	else:
		minor_step = dec * 5.0
		major_step = dec * 10.0
	var log_frac := log(ideal / minor_step) / log(major_step / minor_step)
	var minor_alpha := 1.0 - smoothstep(0.15, 0.85, clampf(log_frac, 0.0, 1.0))
	return {
		"minor_step": minor_step,
		"major_step": major_step,
		"minor_alpha": minor_alpha,
	}


func _format_ruler_alt(meters: float) -> String:
	if not is_finite(meters) or meters < 0.0:
		return "0m"
	if meters >= 1.0e15:
		return "%.1em" % meters
	if meters >= 1.0e12:
		return "%.1fTm" % (meters / 1.0e12)
	if meters >= 1.0e9:
		return "%.1fGm" % (meters / 1.0e9)
	if meters >= 1.0e6:
		return "%.1fMm" % (meters / 1.0e6)
	if meters >= 1000.0:
		var km := meters / 1000.0
		if absf(km - round(km)) < 0.01:
			return "%dkm" % int(round(km))
		return "%.1fkm" % km
	return "%dm" % int(round(meters))


func _draw() -> void:
	var rect := get_playfield_rect()
	var min_dim := minf(rect.size.x, rect.size.y)
	var cx := rect.position.x + rect.size.x * 0.5
	var orb_r := clampf(min_dim * 0.040, 16.0, 34.0)
	var font := UIStyle.get_font_semibold()
	if font == null:
		font = get_theme_default_font()
	var font_bold := UIStyle.get_font_bold()
	if font_bold == null:
		font_bold = font

	# 1. Streaming Altitude Ruler on right edge + subtle vertical flight rail
	_draw_altitude_ruler(rect, cx, font, min_dim)

	# 2. World-anchored Aurora Updraft vertical curtains, Sky Zone Threshold Gates, Record Line & Sky Rings
	_draw_aurora_updrafts(rect, cx, orb_r)
	_draw_zone_threshold_gates(rect, font, min_dim)
	_draw_best_record_line(rect, font, min_dim)
	_draw_sky_rings(rect, cx, orb_r)
	_draw_zone_discovery_halos(rect, min_dim)

	# 3. Floor / Flexing Vapor Trampoline at altitude = 0.0
	var ground_y := _alt_to_y(rect, 0.0)
	var contact_sag_px := clampf(_contact_vis, 0.0, 1.70) * TRAMPOLINE_SAG_PX
	var sx := _squash_vis
	var sy := 1.0 / sx
	var orb_center := Vector2(cx, _alt_to_y(rect, _altitude) + contact_sag_px - orb_r * sy)
	var orb_bottom_y := orb_center.y + orb_r * sy

	if ground_y < rect.end.y + 80.0 and ground_y > rect.position.y - 60.0:
		if _trampoline_level == 0:
			_draw_floor_bar(rect, ground_y)
		else:
			_draw_vapor_trampoline(rect, ground_y, orb_bottom_y)
			if _trampoline_impact_eta >= 0.0 and _trampoline_impact_eta <= 0.45:
				_draw_perfect_timing_ring(Vector2(cx, ground_y - orb_r), orb_r)

	# 4. Landing double neon ripples at altitude = 0.0
	_draw_landing_ripples(rect, cx, min_dim)

	# 4b. Starlight Comet collectible & starbursts in upper sky
	_draw_starlight_comet(rect)

	# 5. World-anchored expanding thruster rings
	_draw_thruster_rings(rect, cx, orb_r, min_dim)

	# 6. World-anchored tapered vertical orb trail
	_draw_orb_trail(rect, cx, orb_r)

	# 6b. Translucent pastel Echo Orb companion (unlocked via Cosmic Fold Void Relic)
	if _echo_orb_level >= 1:
		_draw_echo_orb(rect, cx, orb_r)

	# 7. Hero Vaporwave Orb with elastic trampoline contact, squash-and-stretch, thrusters, & meteor slipstream
	if _meteor_intensity > 0.05:
		_draw_meteor_slipstream(orb_center, orb_r, sy)

	draw_set_transform(orb_center, 0.0, Vector2(sx, sy))
	_draw_hero_orb(Vector2.ZERO, orb_r)
	draw_set_transform(Vector2.ZERO)

	# 7b. Serene Orbital Collector Drones gently orbiting the hero orb
	if _orbital_drones_level >= 1:
		_draw_orbital_drones(orb_center, orb_r)

	# 8. Peak Apex Banners, Floating +Energy Popups, Active Challenge Pill, & Sky Zone Milestone Toast
	if font != null:
		_draw_peak_banners(rect, cx, orb_r, font_bold, min_dim)
		_draw_popups(rect, cx, orb_r, font_bold, min_dim)
		_draw_tap_prompt(orb_center, orb_r * sy, UIStyle.get_font_bold_tracked(), min_dim)
		_draw_zone_toast(rect, font, min_dim)
		_draw_active_challenge_pill(rect, font, min_dim)

	# 9. Sleek Vaporwave Pulse Charge Bar
	_draw_charge_bar(rect, font, min_dim)


func _draw_altitude_ruler(rect: Rect2, cx: float, font: Font, min_dim: float) -> void:
	# Subtle center vertical flight trace
	draw_line(
		Vector2(cx, rect.position.y + 12.0),
		Vector2(cx, rect.position.y + rect.size.y * 0.84),
		Color(0.55, 0.82, 0.92, 0.035),
		1.0
	)

	var top_y := rect.position.y + 12.0
	var bot_y := minf(_ground_anchor_y(rect) + 2.0, rect.position.y + rect.size.y * 0.84)
	var tiers := _compute_nested_ruler_tiers(_view_span_m)
	var minor_step := float(tiers["minor_step"])
	var major_step := float(tiers["major_step"])
	var minor_alpha := float(tiers["minor_alpha"])
	var draw_step := minor_step if minor_alpha >= 0.03 else major_step

	var alt_min := maxf(0.0, ceilf((_y_to_alt(rect, bot_y) - 1.0e-4) / draw_step) * draw_step)
	var alt_max := floorf((_y_to_alt(rect, top_y) + 1.0e-4) / draw_step) * draw_step
	if alt_max < alt_min:
		return

	var right_x := rect.end.x - 4.0
	var label_size := clampi(int(round(min_dim * 0.026)), 18, 28)
	var alt := alt_min
	var guard := 0
	while alt <= alt_max + draw_step * 0.01 and guard < 40:
		guard += 1
		var y := _alt_to_y(rect, alt)
		if y >= top_y and y <= bot_y:
			var major_rem := absf(alt - round(alt / major_step) * major_step)
			var is_major := major_rem <= minor_step * 0.02
			var tier_alpha := 1.0 if is_major else minor_alpha
			var top_fade := clampf((y - top_y) / 36.0, 0.0, 1.0)
			var bot_fade := 1.0 if alt <= 0.01 else clampf((bot_y - y) / 28.0, 0.0, 1.0)
			var alpha := tier_alpha * top_fade * bot_fade
			if alpha > 0.02:
				var tick_len := 16.0 if is_major else 10.0
				draw_line(
					Vector2(right_x - tick_len, y),
					Vector2(right_x, y),
					Color(0.56, 0.80, 0.88, 0.26 * alpha),
					1.8 if is_major else 1.2,
					true
				)
				if font != null:
					var txt := _format_ruler_alt(alt)
					var tw := font.get_string_size(txt, HORIZONTAL_ALIGNMENT_RIGHT, -1, label_size).x
					draw_string(
						font,
						Vector2(right_x - 24.0 - tw, y + label_size * 0.34),
						txt,
						HORIZONTAL_ALIGNMENT_LEFT,
						-1,
						label_size,
						Color(0.80, 0.88, 0.96, 0.58 * alpha)
					)
		alt += draw_step


func _draw_aurora_updrafts(rect: Rect2, cx: float, orb_r: float) -> void:
	var clip_top := rect.position.y + 14.0
	var clip_bot := rect.position.y + rect.size.y * 0.83
	for band_idx in range(AURORA_UPDRAFT_BANDS.size()):
		var band: Array = AURORA_UPDRAFT_BANDS[band_idx]
		var y_bot := _alt_to_y(rect, float(band[0]))
		var y_top := _alt_to_y(rect, float(band[1]))
		if y_bot < clip_top or y_top > clip_bot:
			continue
		var vis_top := maxf(y_top, clip_top)
		var vis_bot := minf(y_bot, clip_bot)
		var vis_h := vis_bot - vis_top
		if vis_h < 6.0:
			continue
		var phase_base := _elapsed * 0.22 + float(band_idx) * 1.1
		var boost_a := 1.20 if _in_updraft else 1.0
		var segs := 8
		for side_val in [-1.0, 1.0]:
			var side: float = float(side_val)
			for strand in range(2):
				var base_offset := orb_r * (2.05 if strand == 0 else 3.05) * side
				var pts := PackedVector2Array()
				for s in range(segs + 1):
					var f := float(s) / float(segs)
					var py := lerpf(vis_top, vis_bot, f)
					var sway := 0.0 if _reduced_motion else sin(phase_base + f * 3.1 + float(strand) * 1.3) * (orb_r * 0.14) * (1.0 - _calm)
					pts.append(Vector2(cx + base_offset + sway, py))
				var col := (
					Color(0.52, 0.94, 0.84, minf(0.11, 0.09 * boost_a))
					if strand == 0
					else Color(0.76, 0.64, 0.98, minf(0.11, 0.075 * boost_a))
				)
				draw_polyline(pts, col, 6.0 if strand == 0 else 4.0, true)


func _draw_zone_threshold_gates(rect: Rect2, font: Font, min_dim: float) -> void:
	var top_y := rect.position.y + 18.0
	var bot_y := rect.position.y + rect.size.y * 0.83
	var left_a := rect.position.x + rect.size.x * 0.06
	var left_b := rect.position.x + rect.size.x * 0.22
	var right_a := rect.position.x + rect.size.x * 0.78
	var right_b := rect.position.x + rect.size.x * 0.94
	var label_sz := clampi(int(round(min_dim * 0.025)), 18, 26)

	for gate in ZONE_GATE_THRESHOLDS:
		var alt := float(gate["alt"])
		var y := _alt_to_y(rect, alt)
		if y < top_y or y > bot_y:
			continue
		var edge_fade := clampf((y - top_y) / 36.0, 0.0, 1.0) * clampf((bot_y - y) / 36.0, 0.0, 1.0)
		var base_a := 0.28 * edge_fade
		if base_a <= 0.01:
			continue
		var tint: Color = gate["color"]
		var bracket_col := Color(tint.r, tint.g, tint.b, base_a)
		# Delicate side brackets only (never a full-width horizontal stripe)
		draw_line(Vector2(left_a, y), Vector2(left_b, y), bracket_col, 2.0, true)
		draw_line(Vector2(left_a, y), Vector2(left_a, y + 7.0), bracket_col, 1.8, true)
		draw_line(Vector2(right_a, y), Vector2(right_b, y), bracket_col, 2.0, true)
		draw_line(Vector2(right_b, y), Vector2(right_b, y + 7.0), bracket_col, 1.8, true)
		if font != null:
			draw_string(
				font,
				Vector2(left_a + 4.0, y - 8.0),
				String(gate["label"]),
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				label_sz,
				Color(tint.r, tint.g, tint.b, 0.68 * edge_fade)
			)


func _draw_zone_discovery_halos(rect: Rect2, min_dim: float) -> void:
	var center := rect.position + rect.size * 0.5
	for h in _zone_halos:
		var t := clampf(float(h["age"]) / float(h["duration"]), 0.0, 1.0)
		# Static (non-expanding) soft ring that only fades in/out: zero looming vection.
		var alpha := sin(t * PI) * 0.16
		if alpha <= 0.005:
			continue
		var col: Color = h["color"]
		var r := min_dim * 0.40
		draw_arc(center, r, 0.0, TAU, 56, Color(col.r, col.g, col.b, alpha), 3.0, true)
		draw_arc(center, r * 0.78, 0.0, TAU, 48, Color(0.56, 0.90, 0.96, alpha * 0.65), 1.8, true)


func _draw_best_record_line(rect: Rect2, font: Font, min_dim: float) -> void:
	if _run_best_altitude >= 1.0:
		_draw_altitude_marker_line(
			rect,
			font,
			min_dim,
			_run_best_altitude,
			"BEST " + _run_best_altitude_text,
			Color(0.96, 0.78, 0.50, 1.0)
		)
	if _best_altitude >= 1.0 and _best_altitude > _run_best_altitude + 1.0:
		_draw_altitude_marker_line(
			rect,
			font,
			min_dim,
			_best_altitude,
			"RECORD " + _best_altitude_text,
			Color(0.92, 0.56, 0.84, 1.0)
		)


func _draw_altitude_marker_line(
	rect: Rect2,
	font: Font,
	min_dim: float,
	alt_m: float,
	tag: String,
	tint: Color
) -> void:
	var marker_y := _alt_to_y(rect, alt_m)
	if marker_y < rect.position.y + 12.0 or marker_y > rect.position.y + rect.size.y * 0.84:
		return

	var lx0 := rect.position.x + rect.size.x * 0.06
	var lx1 := rect.position.x + rect.size.x * 0.24
	var rx0 := rect.position.x + rect.size.x * 0.76
	var rx1 := rect.position.x + rect.size.x * 0.94
	var glow_col := Color(tint.r, tint.g, tint.b, 0.12)
	var line_col := Color(tint.r, tint.g, tint.b, 0.48)

	# Calm side brackets only (never a full-width horizontal stripe across the flight path)
	draw_line(Vector2(lx0, marker_y), Vector2(lx1, marker_y), glow_col, 4.5, true)
	draw_line(Vector2(lx0, marker_y), Vector2(lx1, marker_y), line_col, 1.8, true)
	draw_line(Vector2(lx0, marker_y), Vector2(lx0, marker_y + 5.0), line_col, 1.6, true)

	draw_line(Vector2(rx0, marker_y), Vector2(rx1, marker_y), glow_col, 4.5, true)
	draw_line(Vector2(rx0, marker_y), Vector2(rx1, marker_y), line_col, 1.8, true)
	draw_line(Vector2(rx1, marker_y), Vector2(rx1, marker_y + 5.0), line_col, 1.6, true)

	if font != null:
		var font_sz := clampi(int(round(min_dim * 0.027)), 20, 28)
		var tag_pos := Vector2(lx0 + 4.0, marker_y - 9.0)
		draw_string(
			font,
			tag_pos + Vector2(0.0, 2.0),
			tag,
			HORIZONTAL_ALIGNMENT_LEFT,
			-1,
			font_sz,
			Color(0.04, 0.02, 0.12, 0.68)
		)
		draw_string(
			font,
			tag_pos,
			tag,
			HORIZONTAL_ALIGNMENT_LEFT,
			-1,
			font_sz,
			Color(tint.r, tint.g, tint.b, 0.88)
		)


func _draw_floor_bar(rect: Rect2, ground_y: float) -> void:
	var left_x := rect.position.x + rect.size.x * 0.14
	var right_x := rect.position.x + rect.size.x * 0.86
	var p0 := Vector2(left_x, ground_y)
	var p1 := Vector2(right_x, ground_y)
	var impact := _floor_impact_glow

	var below_rect := Rect2(p0, Vector2(p1.x - p0.x, maxf(16.0, rect.size.y * 0.024)))
	draw_rect(below_rect, Color(0.88, 0.44, 0.70, 0.08 + 0.10 * impact), true)

	draw_line(p0, p1, Color(0.88, 0.44, 0.70, 0.18 + 0.16 * impact), 14.0, true)
	draw_line(p0, p1, Color(0.92, 0.58, 0.80, 0.52 + 0.20 * impact), 6.0, true)
	draw_line(p0, p1, Color(0.98, 0.90, 0.96, 0.84 + 0.08 * impact), 2.2, true)

	for cap in [p0, p1]:
		draw_line(cap + Vector2(0.0, -6.0), cap + Vector2(0.0, 6.0), Color(0.46, 0.86, 0.92, 0.70 + 0.15 * impact), 2.2, true)
		draw_circle(cap, 5.5, Color(0.46, 0.86, 0.92, 0.24 + 0.22 * impact))
		draw_circle(cap, 2.8, Color(0.92, 0.97, 0.99, 0.88))


func _draw_vapor_trampoline(rect: Rect2, ground_y: float, orb_bottom_y: float) -> void:
	var left_x := rect.position.x + rect.size.x * 0.14
	var right_x := rect.position.x + rect.size.x * 0.86
	var post_h := clampf(rect.size.y * 0.068, 64.0, 96.0)
	var stretch_amt := clampf(_flex_vis, 0.0, 1.70)
	var post_pull := stretch_amt * 6.5
	var left_top := Vector2(left_x + post_pull, ground_y + stretch_amt * 2.5)
	var right_top := Vector2(right_x - post_pull, ground_y + stretch_amt * 2.5)
	var left_base := Vector2(left_x, ground_y + post_h)
	var right_base := Vector2(right_x, ground_y + post_h)
	var impact := _floor_impact_glow

	# During coupled contact _trampoline_flex == _trampoline_contact so the band midpoint stays
	# glued 1:1 to orb_bottom_y; after launch, clamp upward ring-out so it never pokes through the orb.
	var raw_sag_px := clampf(_flex_vis, -0.42, 1.70) * TRAMPOLINE_SAG_PX
	var sag_px := maxf(raw_sag_px, orb_bottom_y - ground_y) if raw_sag_px < 0.0 else raw_sag_px
	var mid_anchor_y := left_top.y
	var ctrl := Vector2((left_top.x + right_top.x) * 0.5, mid_anchor_y + (ground_y + sag_px - mid_anchor_y) * 2.0)

	var curve_pts := PackedVector2Array()
	for i in range(TRAMPOLINE_SEGMENTS + 1):
		var t := float(i) / float(TRAMPOLINE_SEGMENTS)
		var omt := 1.0 - t
		var pt := (omt * omt) * left_top + (2.0 * omt * t) * ctrl + (t * t) * right_top
		curve_pts.append(pt)

	# Soft dusty-rose to seafoam translucent energy fill beneath elastic band (warms on deep stretch)
	var tension_t := clampf((stretch_amt - 0.35) / 1.15, 0.0, 1.0)
	var poly := PackedVector2Array()
	var poly_colors := PackedColorArray()
	var sheen_alpha := 0.10 + 0.10 * impact + 0.12 * tension_t
	var top_fill := Color(0.88, 0.44, 0.72, sheen_alpha).lerp(Color(0.96, 0.74, 0.52, sheen_alpha), tension_t * 0.55)
	var bot_fill := Color(0.44, 0.84, 0.92, sheen_alpha * 0.35)
	for pt in curve_pts:
		poly.append(pt)
		poly_colors.append(top_fill)
	poly.append(right_base)
	poly_colors.append(bot_fill)
	poly.append(left_base)
	poly_colors.append(bot_fill)
	draw_polygon(poly, poly_colors)

	# Soft pastel rose-lavender anchor posts with coil rings (subtle inward elastic flex)
	for leg in [[left_top, left_base], [right_top, right_base]]:
		var a: Vector2 = leg[0]
		var b: Vector2 = leg[1]
		draw_line(a, b, Color(0.88, 0.46, 0.74, 0.22 + 0.18 * impact + 0.12 * tension_t), 10.0, true)
		draw_line(a, b, Color(0.92, 0.66, 0.84, 0.80), 2.8, true)
		for ring_frac in [0.28, 0.54, 0.80]:
			var ring_p := a.lerp(b, ring_frac)
			draw_line(Vector2(ring_p.x - 5.5, ring_p.y), Vector2(ring_p.x + 5.5, ring_p.y), Color(0.88, 0.48, 0.74, 0.72), 2.0, true)
		draw_circle(a, 6.5 + 1.5 * tension_t, Color(0.46, 0.86, 0.92, 0.32 + 0.20 * impact + 0.14 * tension_t))
		draw_circle(a, 3.0, Color(0.94, 0.98, 0.99, 0.90))
		draw_circle(b, 4.5, Color(0.88, 0.46, 0.74, 0.62))

	# 24-segment glowing pastel aqua/rose Bezier elastic band (warms under high-speed tension)
	var band_aqua := Color(0.46, 0.86, 0.92, 0.58 + 0.18 * impact).lerp(Color(0.96, 0.76, 0.56, 0.78), tension_t * 0.60)
	var mid_band_col := Color(0.98, 0.84, 0.50, 0.80) if _trampoline_perfect_window else band_aqua
	var outer_band_col := Color(0.96, 0.74, 0.42, 0.34) if _trampoline_perfect_window else Color(0.88, 0.44, 0.72, 0.20 + 0.16 * impact + 0.14 * tension_t)
	draw_polyline(curve_pts, outer_band_col, 15.0 + 3.5 * tension_t, true)
	draw_polyline(curve_pts, mid_band_col, 6.5 + 1.5 * tension_t, true)
	draw_polyline(curve_pts, Color(0.92, 0.97, 0.99, 0.86 + 0.08 * impact), 2.4, true)


func _draw_sky_rings(rect: Rect2, cx: float, orb_r: float) -> void:
	var rx := orb_r * 2.45
	var ry := orb_r * 0.62
	for r_data in _sky_rings:
		var alt := float(r_data.get("altitude", 0.0))
		var collected := bool(r_data.get("collected", false))
		var is_prism := bool(r_data.get("is_prism", false))
		var y := _alt_to_y(rect, alt)
		if y < rect.position.y + 16.0 or y > rect.position.y + rect.size.y * 0.83:
			continue
		var alpha := 0.16 if collected else (0.76 if is_prism else 0.62)
		var rim_col: Color
		var glow_col: Color
		if is_prism:
			rim_col = Color(0.98, 0.86, 0.48, alpha) if not collected else Color(0.96, 0.80, 0.48, alpha * 0.5)
			glow_col = Color(0.96, 0.66, 0.44, alpha * 0.34)
		else:
			rim_col = Color(0.76, 0.64, 0.96, alpha * 0.55) if collected else Color(0.50, 0.90, 0.96, alpha)
			glow_col = Color(0.92, 0.54, 0.80, alpha * 0.28)
		var pts := PackedVector2Array()
		var segs := 28
		for i in range(segs + 1):
			var a := (float(i) / float(segs)) * TAU
			pts.append(Vector2(cx + cos(a) * rx, y + sin(a) * ry))
		draw_polyline(pts, glow_col, 8.5 if is_prism else 7.0, true)
		draw_polyline(pts, rim_col, 2.8 if is_prism else 2.2, true)
		if is_prism and not collected:
			var inner_pts := PackedVector2Array()
			for i in range(segs + 1):
				var a := (float(i) / float(segs)) * TAU
				inner_pts.append(Vector2(cx + cos(a) * rx * 0.84, y + sin(a) * ry * 0.84))
			draw_polyline(inner_pts, Color(0.99, 0.94, 0.74, 0.55), 1.4, true)

	for b in _ring_bursts:
		var t := clampf(float(b["age"]) / float(b["duration"]), 0.0, 1.0)
		var ease_t := 1.0 - pow(1.0 - t, 2.4)
		var is_prism := bool(b.get("is_prism", false))
		var y := _alt_to_y(rect, float(b["altitude"]))
		var bx := rx * (1.0 + (0.95 if is_prism else 0.75) * ease_t)
		var by := ry * (1.0 + (0.95 if is_prism else 0.75) * ease_t)
		var b_pts := PackedVector2Array()
		for i in range(29):
			var a := (float(i) / 28.0) * TAU
			b_pts.append(Vector2(cx + cos(a) * bx, y + sin(a) * by))
		var burst_col := Color(0.99, 0.88, 0.52, (1.0 - t) * 0.68) if is_prism else Color(0.98, 0.86, 0.54, (1.0 - t) * 0.55)
		draw_polyline(b_pts, burst_col, 2.8 if is_prism else 2.4, true)


func _draw_orbital_drones(orb_center: Vector2, orb_r: float) -> void:
	var count := clampi(_orbital_drones_level, 1, 6)
	var orbit_rx := orb_r * 2.55
	var orbit_ry := orb_r * 1.15
	var base_phase := 0.0 if _reduced_motion else _elapsed * 0.65
	for i in range(count):
		var angle := base_phase + (float(i) / float(count)) * TAU
		var pos := orb_center + Vector2(cos(angle) * orbit_rx, sin(angle) * orbit_ry)
		var depth_scale := 0.82 + 0.18 * sin(angle)
		var dr := maxf(4.2, orb_r * 0.21 * depth_scale)
		draw_circle(pos, dr * 1.9, Color(0.50, 0.88, 0.94, 0.18))
		draw_circle(pos, dr, Color(0.88, 0.56, 0.86, 0.92))
		draw_circle(pos, dr * 0.48, Color(0.96, 0.98, 1.0, 0.95))


func _draw_echo_orb(rect: Rect2, cx: float, orb_r: float) -> void:
	var echo_alt := _altitude
	var echo_sag := 0.0
	var echo_sy := 1.0
	if _trail_alts.size() >= 8:
		var sample: Dictionary = _trail_alts[_trail_alts.size() - 8]
		echo_alt = float(sample.get("alt", _altitude))
		echo_sag = float(sample.get("sag_px", 0.0))
		echo_sy = float(sample.get("sy", 1.0))
	var sway_x := (orb_r * 1.55) if _reduced_motion else (sin(_elapsed * 0.42) * orb_r * 1.55)
	var echo_r := orb_r * 0.72
	var echo_center := Vector2(
		cx + sway_x,
		_alt_to_y(rect, echo_alt) + echo_sag - echo_r * echo_sy
	)
	if echo_center.y < rect.position.y - 40.0 or echo_center.y > rect.end.y + 40.0:
		return
	draw_circle(echo_center, echo_r * 2.1, Color(0.74, 0.58, 0.98, 0.10))
	draw_circle(echo_center, echo_r * 1.32, Color(0.56, 0.92, 0.96, 0.18))
	draw_circle(echo_center, echo_r, Color(0.84, 0.72, 0.99, 0.52))
	draw_circle(echo_center, echo_r * 0.52, Color(0.98, 0.94, 1.0, 0.68))
	draw_arc(echo_center, echo_r * 1.05, 0.0, TAU, 28, Color(0.96, 0.84, 0.62, 0.42), 1.4, true)


func _compute_comet_pos(rect: Rect2, t_raw: float) -> Vector2:
	var t := clampf(t_raw, 0.0, 1.0)
	var start_x := (rect.position.x - 24.0) if _comet_left_to_right else (rect.end.x + 24.0)
	var end_x := (rect.end.x + 24.0) if _comet_left_to_right else (rect.position.x - 24.0)
	var x := lerpf(start_x, end_x, t)
	var y := rect.position.y + rect.size.y * _comet_y_frac + sin(t * PI) * -18.0
	return Vector2(x, y)


func _draw_perfect_timing_ring(target_center: Vector2, orb_r: float) -> void:
	var frac := clampf(1.0 - (_trampoline_impact_eta / 0.45), 0.0, 1.0)
	var ring_r := lerpf(orb_r * 2.6, orb_r * 1.05, frac)
	var ring_alpha := lerpf(0.0, 0.55, frac)
	if ring_alpha <= 0.01:
		return
	draw_arc(target_center, ring_r, 0.0, TAU, 44, Color(0.98, 0.84, 0.50, ring_alpha), 2.4, true)
	draw_arc(target_center, orb_r * 1.05, 0.0, TAU, 36, Color(0.98, 0.88, 0.62, ring_alpha * 0.34), 1.3, true)


func _draw_starlight_comet(rect: Rect2) -> void:
	if _comet_active:
		var head := _compute_comet_pos(rect, _comet_progress)
		_comet_screen_pos = head
		var edge_fade := smoothstep(0.0, 0.06, _comet_progress) * (1.0 - smoothstep(0.94, 1.0, _comet_progress))
		if edge_fade > 0.01:
			# Smooth tapered curved pastel lavender-gold tail
			var tail_steps := 12
			var prev_pt := head
			for i in range(1, tail_steps + 1):
				var frac := float(i) / float(tail_steps)
				var sample_t := clampf(_comet_progress - frac * 0.14, 0.0, 1.0)
				var pt := _compute_comet_pos(rect, sample_t)
				var alpha := (1.0 - frac) * (1.0 - frac) * 0.58 * edge_fade
				var width := lerpf(7.5, 1.4, frac)
				var col := Color(0.98, 0.86, 0.56, alpha).lerp(Color(0.76, 0.64, 0.98, alpha), frac)
				draw_line(prev_pt, pt, col, width, true)
				prev_pt = pt

			# Soft pastel halo & 4-point star core
			draw_circle(head, 22.0, Color(0.78, 0.66, 0.98, 0.16 * edge_fade))
			draw_circle(head, 13.0, Color(0.98, 0.86, 0.54, 0.30 * edge_fade))
			draw_circle(head, 6.5, Color(0.99, 0.96, 0.88, 0.92 * edge_fade))
			var star_arm := 12.5
			draw_line(head + Vector2(-star_arm, 0.0), head + Vector2(star_arm, 0.0), Color(0.99, 0.94, 0.78, 0.86 * edge_fade), 2.0, true)
			draw_line(head + Vector2(0.0, -star_arm), head + Vector2(0.0, star_arm), Color(0.99, 0.94, 0.78, 0.86 * edge_fade), 2.0, true)

	# Pastel gold-aqua starbursts when a Starlight Comet is collected
	for b in _comet_bursts:
		var t := clampf(float(b["age"]) / float(b["duration"]), 0.0, 1.0)
		var ease_t := 1.0 - pow(1.0 - t, 2.5)
		var pos: Vector2 = b["pos"]
		var alpha := (1.0 - t) * 0.85
		draw_arc(pos, 10.0 + 46.0 * ease_t, 0.0, TAU, 36, Color(0.98, 0.86, 0.54, alpha * 0.72), 2.4, true)
		draw_arc(pos, 6.0 + 30.0 * ease_t, 0.0, TAU, 28, Color(0.52, 0.92, 0.96, alpha * 0.64), 1.8, true)
		for k in range(8):
			var ang := float(k) * (TAU / 8.0) + 0.25
			var r0 := 8.0 + 18.0 * ease_t
			var r1 := 16.0 + 44.0 * ease_t
			var ray_col := Color(0.99, 0.88, 0.56, alpha) if (k % 2 == 0) else Color(0.56, 0.94, 0.96, alpha)
			draw_line(pos + Vector2(cos(ang), sin(ang)) * r0, pos + Vector2(cos(ang), sin(ang)) * r1, ray_col, 2.2, true)


func _draw_active_challenge_pill(rect: Rect2, font: Font, min_dim: float) -> void:
	if _active_challenge_name.is_empty():
		return
	var text := "◆ TRIAL: %s  (%s / %s)" % [
		_active_challenge_name.to_upper(),
		_run_best_altitude_text,
		_active_challenge_target_text,
	]
	var max_pill_w := maxf(80.0, rect.size.x - 28.0)
	var max_text_w := maxf(40.0, max_pill_w - 32.0)
	var font_sz := clampi(int(round(min_dim * 0.025)), 18, 26)
	var tw := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, font_sz).x
	while tw > max_text_w and font_sz > 14:
		font_sz -= 1
		tw = font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, font_sz).x
	var pill_w := minf(max_pill_w, tw + 44.0)
	var pill_h := float(font_sz) + 26.0
	var top_offset := 102.0 if not _zone_toast.is_empty() else 18.0
	var pill_rect := Rect2(
		rect.position.x + (rect.size.x - pill_w) * 0.5,
		rect.position.y + top_offset,
		pill_w,
		pill_h
	)
	_toast_style.bg_color = Color(0.09, 0.14, 0.22, 0.82)
	_toast_style.border_color = Color(0.54, 0.92, 0.80, 0.78)
	draw_style_box(_toast_style, pill_rect)
	var draw_w := maxf(24.0, pill_rect.size.x - 16.0)
	var text_pos := Vector2(
		pill_rect.position.x + (pill_rect.size.x - minf(tw, draw_w)) * 0.5,
		pill_rect.position.y + pill_rect.size.y * 0.5 + float(font_sz) * 0.35
	)
	draw_string(font, text_pos, text, HORIZONTAL_ALIGNMENT_LEFT, draw_w, font_sz, Color(0.86, 0.99, 0.94, 0.96))


func _draw_landing_ripples(rect: Rect2, cx: float, min_dim: float) -> void:
	for r in _landing_ripples:
		var t := clampf(float(r["age"]) / float(r["duration"]), 0.0, 1.0)
		var ease_t := 1.0 - pow(1.0 - t, 2.5)
		var center := Vector2(cx, _alt_to_y(rect, float(r["altitude"])))
		var is_tramp := bool(r["used_trampoline"])
		var max_rad := min_dim * (0.15 if is_tramp else 0.11)
		var outer_col := Color(0.46, 0.86, 0.92, (1.0 - t) * 0.24)
		var inner_col := Color(0.90, 0.48, 0.74, (1.0 - t) * 0.18)

		draw_arc(center, max_rad * (0.15 + 0.85 * ease_t), PI, TAU, 36, outer_col, 2.4, true)
		if t > 0.12:
			var t2 := clampf((t - 0.12) / 0.88, 0.0, 1.0)
			draw_arc(center, max_rad * 0.68 * t2, PI, TAU, 32, inner_col, 1.8, true)


func _draw_thruster_rings(rect: Rect2, cx: float, orb_r: float, min_dim: float) -> void:
	for ring in _thruster_rings:
		var t := clampf(float(ring["age"]) / float(ring["duration"]), 0.0, 1.0)
		var ease_t := 1.0 - pow(1.0 - t, 2.8)
		var alt := float(ring["altitude"])
		var center := Vector2(cx, _alt_to_y(rect, alt) - orb_r * 0.4)
		var is_auto := bool(ring["is_auto"])

		var primary := Color(0.74, 0.60, 0.96, 1.0) if is_auto else Color(0.46, 0.88, 0.94, 1.0)
		var secondary := Color(0.96, 0.78, 0.52, 1.0) if is_auto else Color(0.90, 0.48, 0.74, 1.0)

		var max_r := min_dim * (0.08 if is_auto else 0.10)
		var r_outer := max_r * (0.20 + 0.80 * ease_t)
		var r_inner := r_outer * 0.70

		draw_arc(center, r_outer, 0.0, TAU, 40, Color(primary.r, primary.g, primary.b, (1.0 - t) * 0.30), 2.0, true)
		draw_arc(center, r_inner, 0.0, TAU, 36, Color(secondary.r, secondary.g, secondary.b, (1.0 - t) * 0.20), 1.6, true)


func _draw_orb_trail(rect: Rect2, cx: float, orb_r: float) -> void:
	# Idle Calm progressively shortens the trail (less moving streak in peripheral vision).
	var trim := int(float(_trail_alts.size()) * _calm * 0.7)
	var trail: Array[Dictionary] = _trail_alts.slice(trim)
	var count := trail.size()
	if count < 2:
		return

	if _active_trail_style_key == "starlight_beads":
		for i in range(0, count - 1, 2):
			var frac := float(i + 1) / float(count)
			var s: Dictionary = trail[i]
			var pt := Vector2(cx, _alt_to_y(rect, float(s["alt"])) + float(s["sag_px"]) - orb_r * float(s["sy"]))
			var bead_r := maxf(2.2, orb_r * 0.34 * frac)
			var col := Color(0.96, 0.80, 0.56, 0.38 * frac * frac).lerp(Color(0.56, 0.92, 0.96, 0.50 * frac * frac), frac)
			draw_circle(pt, bead_r * 1.8, Color(col.r, col.g, col.b, col.a * 0.32))
			draw_circle(pt, bead_r, col)
			draw_circle(pt, bead_r * 0.45, Color(0.98, 0.97, 1.0, col.a * 0.90))
		return

	if _active_trail_style_key == "prism_helix":
		var col_a := Color(0.48, 0.90, 0.96, 1.0)
		var col_b := Color(0.80, 0.62, 0.98, 1.0)
		for strand_val in [-1.0, 1.0]:
			var strand: float = float(strand_val)
			var base_col := col_a if strand > 0.0 else col_b
			for i in range(count - 1):
				var frac0 := float(i) / float(count)
				var frac1 := float(i + 1) / float(count)
				var s0: Dictionary = trail[i]
				var s1: Dictionary = trail[i + 1]
				var amp0 := orb_r * 0.62 * (1.0 - frac0 * 0.55)
				var amp1 := orb_r * 0.62 * (1.0 - frac1 * 0.55)
				var ox0 := sin(float(i) * 0.55 + _elapsed * 0.50) * amp0 * strand
				var ox1 := sin(float(i + 1) * 0.55 + _elapsed * 0.50) * amp1 * strand
				var p0 := Vector2(cx + ox0, _alt_to_y(rect, float(s0["alt"])) + float(s0["sag_px"]) - orb_r * float(s0["sy"]))
				var p1 := Vector2(cx + ox1, _alt_to_y(rect, float(s1["alt"])) + float(s1["sag_px"]) - orb_r * float(s1["sy"]))
				var alpha := 0.42 * frac1 * frac1
				var w := maxf(1.5, orb_r * 0.28 * frac1)
				draw_line(p0, p1, Color(base_col.r, base_col.g, base_col.b, alpha), w, true)
		return

	if _active_trail_style_key == "nebula_mist":
		for i in range(0, count - 1, 2):
			var frac := float(i + 1) / float(count)
			var s: Dictionary = trail[i]
			var sway := sin(float(i) * 0.7 + _elapsed * 0.35) * orb_r * 0.25
			var pt := Vector2(cx + sway, _alt_to_y(rect, float(s["alt"])) + float(s["sag_px"]) - orb_r * float(s["sy"]))
			var mist_r := orb_r * (0.55 + 0.65 * (1.0 - frac * 0.5))
			var col := Color(0.84, 0.56, 0.90, 1.0).lerp(Color(0.50, 0.86, 0.94, 1.0), frac)
			draw_circle(pt, mist_r, Color(col.r, col.g, col.b, 0.14 * frac * frac))
			draw_circle(pt, mist_r * 0.55, Color(col.r, col.g, col.b, 0.18 * frac * frac))
		return

	# Default: Silk Ribbon
	var col_tail := Color(0.88, 0.46, 0.74, 1.0)
	var col_head := Color(0.46, 0.88, 0.94, 1.0)
	for i in range(count - 1):
		var frac := float(i + 1) / float(count)
		var s0: Dictionary = trail[i]
		var s1: Dictionary = trail[i + 1]
		var p0 := Vector2(cx, _alt_to_y(rect, float(s0["alt"])) + float(s0["sag_px"]) - orb_r * float(s0["sy"]))
		var p1 := Vector2(cx, _alt_to_y(rect, float(s1["alt"])) + float(s1["sag_px"]) - orb_r * float(s1["sy"]))
		var seg_col := col_tail.lerp(col_head, frac)
		var width := maxf(1.6, orb_r * 1.05 * frac * frac)
		var alpha := 0.34 * frac * frac
		draw_line(p0, p1, Color(seg_col.r, seg_col.g, seg_col.b, alpha), width, true)


func _draw_meteor_slipstream(orb_center: Vector2, orb_r: float, sy: float) -> void:
	var alpha := clampf(_meteor_intensity * 0.55, 0.0, 0.55)
	var shock_center := orb_center + Vector2(0.0, orb_r * (sy - 1.0) * 0.35)
	var shock_r := orb_r * (1.36 + 0.14 * _meteor_intensity)

	# Sleek curved warm sunset-peach/amber aerodynamic bow shock arc underneath the falling orb
	draw_arc(shock_center, shock_r * 1.12, 0.15 * PI, 0.85 * PI, 28, Color(0.96, 0.72, 0.44, alpha * 0.42), 7.0, true)
	draw_arc(shock_center, shock_r, 0.15 * PI, 0.85 * PI, 28, Color(0.98, 0.84, 0.56, alpha * 0.92), 2.8, true)

	# Soft glowing tapered heat ribbons trailing upward behind the falling orb
	var ribbon_offsets := [-orb_r * 0.95, -orb_r * 0.46, orb_r * 0.46, orb_r * 0.95]
	var ribbon_len := orb_r * (2.5 + 2.4 * _meteor_intensity)
	for i in range(ribbon_offsets.size()):
		var rx := float(ribbon_offsets[i])
		var is_outer := absf(rx) > orb_r * 0.7
		var start_y := orb_center.y + (orb_r * 0.05 if is_outer else -orb_r * 0.55)
		var len_scale := 0.85 if is_outer else 1.10
		var sway := 0.0 if _reduced_motion else sin(_elapsed * 1.1 + float(i) * 1.65) * 1.0 * (1.0 - _calm)
		var p_bot := Vector2(orb_center.x + rx, start_y)
		var p_mid := Vector2(orb_center.x + rx * 0.94 + sway, start_y - ribbon_len * len_scale * 0.48)
		var p_top := Vector2(orb_center.x + rx * 0.86 - sway * 0.5, start_y - ribbon_len * len_scale)
		var base_col := Color(0.96, 0.78, 0.50, alpha * 0.72) if is_outer else Color(0.90, 0.46, 0.74, alpha * 0.62)
		var tip_col := Color(base_col.r, base_col.g, base_col.b, 0.0)
		draw_line(p_bot, p_mid, base_col, 3.2 if is_outer else 2.4, true)
		draw_line(p_mid, p_top, tip_col.lerp(base_col, 0.35), 1.4, true)


func _draw_hero_orb(center: Vector2, orb_r: float) -> void:
	var outer_r := orb_r * (2.25 + 0.12 * _flash + 0.10 * minf(_boost, 1.0))
	var mid_r := orb_r * (1.38 + 0.06 * _flash)

	# Skin-tinted calm pastel lo-fi Vaporwave aura (zero strobing or harsh contrast)
	var aura_outer := Color(0.86, 0.48, 0.74, 0.10 + 0.03 * _flash)
	var aura_mid := Color(0.48, 0.84, 0.92, 0.24 + 0.05 * _flash)
	var body_col := Color(0.50, 0.86, 0.92, 1.0).lerp(Color(0.92, 0.58, 0.80, 1.0), 0.38)
	var core_col := Color(0.94, 0.96, 0.98, 0.90)

	match _active_orb_skin_key:
		"sakura_bloom":
			aura_outer = Color(0.96, 0.64, 0.82, 0.12 + 0.03 * _flash)
			aura_mid = Color(0.98, 0.76, 0.86, 0.24 + 0.05 * _flash)
			body_col = Color(0.96, 0.68, 0.82, 0.92)
			core_col = Color(0.99, 0.93, 0.96, 0.92)
		"prism_facet":
			aura_outer = Color(0.76, 0.62, 0.98, 0.12 + 0.03 * _flash)
			aura_mid = Color(0.96, 0.84, 0.56, 0.22 + 0.05 * _flash)
			body_col = Color(0.76, 0.66, 0.96, 0.92)
			core_col = Color(0.98, 0.92, 0.78, 0.92)
		"solar_halo":
			aura_outer = Color(0.98, 0.70, 0.46, 0.12 + 0.03 * _flash)
			aura_mid = Color(0.98, 0.84, 0.56, 0.24 + 0.05 * _flash)
			body_col = Color(0.96, 0.76, 0.50, 0.92)
			core_col = Color(0.99, 0.95, 0.84, 0.92)
		"void_eclipse":
			aura_outer = Color(0.46, 0.88, 0.96, 0.13 + 0.03 * _flash)
			aura_mid = Color(0.62, 0.46, 0.94, 0.25 + 0.05 * _flash)
			body_col = Color(0.16, 0.10, 0.30, 0.92)
			core_col = Color(0.24, 0.15, 0.42, 0.88)
		"astral_crown":
			aura_outer = Color(0.98, 0.88, 0.58, 0.13 + 0.03 * _flash)
			aura_mid = Color(0.84, 0.82, 0.98, 0.24 + 0.05 * _flash)
			body_col = Color(0.97, 0.88, 0.64, 0.92)
			core_col = Color(0.99, 0.98, 0.92, 0.92)

	draw_circle(center, outer_r, aura_outer)
	draw_circle(center, mid_r, aura_mid)

	# Twin Booster Rocket plasma flame plumes streaming downward beneath both nozzles
	if _rocket_burn_remaining > 0.0:
		_draw_rocket_plumes(center, orb_r)

	draw_circle(center, orb_r, body_col)
	draw_circle(center, orb_r * 0.54, core_col)

	# Delicate skin-specific calm pastel embellishments (rotation <= 0.45 rad/s)
	match _active_orb_skin_key:
		"sakura_bloom":
			var rot := _elapsed * 0.40
			for p in range(5):
				var ang := rot + float(p) * (TAU / 5.0)
				var petal_c := center + Vector2(cos(ang), sin(ang)) * (orb_r * 0.52)
				draw_circle(petal_c, orb_r * 0.24, Color(0.99, 0.82, 0.90, 0.62))
			draw_circle(center, orb_r * 0.22, Color(0.98, 0.86, 0.62, 0.85))
		"prism_facet":
			var rot := _elapsed * 0.32
			var d_pts := PackedVector2Array()
			for v in range(5):
				var ang := rot + float(v % 4) * (TAU / 4.0)
				d_pts.append(center + Vector2(cos(ang), sin(ang)) * (orb_r * 0.78))
			draw_polyline(d_pts, Color(0.98, 0.88, 0.62, 0.78), 1.8, true)
			var inner_d := PackedVector2Array()
			for v in range(5):
				var ang := -rot * 0.8 + float(v % 4) * (TAU / 4.0) + PI * 0.25
				inner_d.append(center + Vector2(cos(ang), sin(ang)) * (orb_r * 0.46))
			draw_polyline(inner_d, Color(0.56, 0.92, 0.98, 0.65), 1.4, true)
		"solar_halo":
			var ring_pts := PackedVector2Array()
			var tilt := -0.32
			var ct := cos(tilt)
			var st := sin(tilt)
			for i in range(29):
				var a := (float(i) / 28.0) * TAU
				var lx := cos(a) * orb_r * 1.48
				var ly := sin(a) * orb_r * 0.42
				ring_pts.append(center + Vector2(lx * ct - ly * st, lx * st + ly * ct))
			draw_polyline(ring_pts, Color(0.99, 0.88, 0.60, 0.74), 2.2, true)
		"void_eclipse":
			draw_arc(center, orb_r * 1.02, 0.0, TAU, 36, Color(0.50, 0.92, 0.98, 0.86), 2.8, true)
			draw_arc(center, orb_r * 0.80, 0.0, TAU, 32, Color(0.84, 0.64, 0.98, 0.56), 1.6, true)
		"astral_crown":
			var arm := orb_r * 1.24
			draw_line(center + Vector2(-arm, 0.0), center + Vector2(arm, 0.0), Color(0.99, 0.94, 0.76, 0.78), 2.0, true)
			draw_line(center + Vector2(0.0, -arm), center + Vector2(0.0, arm), Color(0.99, 0.94, 0.76, 0.78), 2.0, true)
			draw_arc(center, orb_r * 0.96, 0.0, TAU, 32, Color(0.98, 0.88, 0.58, 0.68), 1.6, true)

	# Twin miniature Vaporwave thruster pods tucked at lower-left/right flanks
	if _booster_rocket_level >= 1:
		_draw_booster_thrusters(center, orb_r)

	if _boost > 0.08 or _flash > 0.08:
		var flare_alpha := clampf(_flash * 0.18 + minf(_boost, 1.0) * 0.14, 0.0, 0.24)
		var flare_r := orb_r * (1.42 + 0.12 * _flash + 0.08 * minf(_boost, 1.0))
		draw_arc(center, flare_r, 0.0, TAU, 32, Color(0.86, 0.94, 0.98, flare_alpha), 1.6, true)


func _draw_booster_thrusters(center: Vector2, orb_r: float) -> void:
	var pod_w := orb_r * 0.24
	var pod_h := orb_r * 0.34
	var is_burning := _rocket_burn_remaining > 0.0
	var rim_col := Color(0.96, 0.78, 0.50, 0.95) if is_burning else Color(0.46, 0.88, 0.94, 0.85)
	var body_col := Color(0.22, 0.14, 0.38, 0.96)
	var nozzle_col := Color(0.90, 0.46, 0.74, 0.90) if is_burning else Color(0.74, 0.60, 0.96, 0.84)

	for side in [-1.0, 1.0]:
		var pod_c := center + Vector2(side * orb_r * 0.58, orb_r * 0.42)
		var pod_pts := PackedVector2Array([
			pod_c + Vector2(-pod_w * 0.42, -pod_h * 0.55),
			pod_c + Vector2(pod_w * 0.42, -pod_h * 0.55),
			pod_c + Vector2(pod_w * 0.58, pod_h * 0.45),
			pod_c + Vector2(-pod_w * 0.58, pod_h * 0.45),
		])
		draw_colored_polygon(pod_pts, body_col)
		draw_polyline(
			PackedVector2Array([pod_pts[0], pod_pts[1], pod_pts[2], pod_pts[3], pod_pts[0]]),
			rim_col,
			1.5,
			true
		)
		# Flared nozzle bell & pastel trim line
		var noz_y := pod_c.y + pod_h * 0.48
		draw_line(
			Vector2(pod_c.x - pod_w * 0.54, noz_y),
			Vector2(pod_c.x + pod_w * 0.54, noz_y),
			nozzle_col,
			2.6,
			true
		)
		draw_circle(pod_c + Vector2(0.0, -pod_h * 0.12), orb_r * 0.065, rim_col)


func _draw_rocket_plumes(center: Vector2, orb_r: float) -> void:
	var burn_frac := 1.0
	if _rocket_burn_duration > 0.0:
		burn_frac = clampf(_rocket_burn_remaining / _rocket_burn_duration, 0.20, 1.0)
	var flicker := 1.0
	var plume_len := orb_r * (1.85 + 0.95 * burn_frac) * flicker

	for side in [-1.0, 1.0]:
		var noz := center + Vector2(side * orb_r * 0.58, orb_r * 0.58)
		var outer_pts := PackedVector2Array([
			noz + Vector2(-orb_r * 0.21, 0.0),
			noz + Vector2(orb_r * 0.21, 0.0),
			noz + Vector2(0.0, plume_len),
		])
		var mid_pts := PackedVector2Array([
			noz + Vector2(-orb_r * 0.13, 0.0),
			noz + Vector2(orb_r * 0.13, 0.0),
			noz + Vector2(0.0, plume_len * 0.72),
		])
		var core_pts := PackedVector2Array([
			noz + Vector2(-orb_r * 0.068, 0.0),
			noz + Vector2(orb_r * 0.068, 0.0),
			noz + Vector2(0.0, plume_len * 0.42),
		])
		if _stage_three_active:
			draw_colored_polygon(outer_pts, Color(0.78, 0.52, 0.98, 0.78))
			draw_colored_polygon(mid_pts, Color(0.98, 0.82, 0.48, 0.88))
			draw_colored_polygon(core_pts, Color(0.98, 0.98, 1.0, 0.96))
		elif _stage_two_active:
			draw_colored_polygon(outer_pts, Color(0.48, 0.88, 0.96, 0.72))
			draw_colored_polygon(mid_pts, Color(0.76, 0.54, 0.98, 0.84))
			draw_colored_polygon(core_pts, Color(0.98, 0.94, 0.80, 0.95))
		else:
			draw_colored_polygon(outer_pts, Color(0.96, 0.78, 0.50, 0.68))
			draw_colored_polygon(mid_pts, Color(0.90, 0.46, 0.74, 0.82))
			draw_colored_polygon(core_pts, Color(0.84, 0.97, 0.99, 0.94))


func _draw_zone_toast(rect: Rect2, font: Font, min_dim: float) -> void:
	if _zone_toast.is_empty():
		return
	var age := float(_zone_toast.get("age", 0.0))
	var duration := maxf(0.1, float(_zone_toast.get("duration", 2.9)))
	var t := clampf(age / duration, 0.0, 1.0)
	var alpha := smoothstep(0.0, 0.12, t) * (1.0 - smoothstep(0.72, 1.0, t))
	if alpha <= 0.01:
		return

	var text := String(_zone_toast.get("text", ""))
	if text.is_empty():
		return
	var accent: Color = _zone_toast.get("accent", Color(0.96, 0.78, 0.50, 1.0))
	var max_pill_w := maxf(80.0, rect.size.x - 24.0)
	var max_text_w := maxf(40.0, max_pill_w - 32.0)
	var font_sz := clampi(int(round(min_dim * 0.026)), 18, 27)
	var tw := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, font_sz).x
	while tw > max_text_w and font_sz > 14:
		font_sz -= 1
		tw = font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, font_sz).x
	var pill_w := minf(max_pill_w, tw + 48.0)
	var pill_h := float(font_sz) + 26.0
	var pill_rect := Rect2(
		rect.position.x + (rect.size.x - pill_w) * 0.5,
		rect.position.y + 24.0,
		pill_w,
		pill_h
	)

	_toast_style.bg_color = Color(0.09, 0.045, 0.19, 0.90 * alpha)
	_toast_style.border_color = Color(accent.r, accent.g, accent.b, 0.84 * alpha)
	draw_style_box(_toast_style, pill_rect)

	var draw_w := maxf(24.0, pill_rect.size.x - 16.0)
	var text_pos := Vector2(
		pill_rect.position.x + (pill_rect.size.x - minf(tw, draw_w)) * 0.5,
		pill_rect.position.y + pill_rect.size.y * 0.5 + float(font_sz) * 0.35
	)
	draw_string(
		font,
		text_pos,
		text,
		HORIZONTAL_ALIGNMENT_LEFT,
		draw_w,
		font_sz,
		Color(minf(1.0, accent.r + 0.06), minf(1.0, accent.g + 0.08), minf(1.0, accent.b + 0.10), alpha)
	)


func _draw_peak_banners(rect: Rect2, cx: float, orb_r: float, font: Font, min_dim: float) -> void:
	var font_sz := clampi(int(round(min_dim * 0.036)), 22, 36)
	for b in _peak_banners:
		var t := clampf(float(b["age"]) / float(b["duration"]), 0.0, 1.0)
		var alpha := 1.0 - pow(t, 1.8)
		var alt := float(b["altitude"])
		var is_record := bool(b["is_record"])
		var text := String(b["text"])
		var base_y := (float(b["screen_y"]) if b.has("screen_y") else (_alt_to_y(rect, alt) - orb_r * 1.9)) - 28.0 * t
		var tw := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, font_sz).x
		var pos := Vector2(cx - tw * 0.5, base_y)
		var col := Color(0.98, 0.86, 0.54, alpha) if is_record else Color(0.56, 0.92, 0.96, alpha)
		var shadow := Color(0.52, 0.24, 0.46, alpha * 0.68) if is_record else Color(0.05, 0.02, 0.14, alpha * 0.72)

		draw_string(font, pos + Vector2(0.0, 2.5), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_sz, shadow)
		draw_string(font, pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_sz, col)


func _draw_popups(rect: Rect2, cx: float, orb_r: float, font: Font, min_dim: float) -> void:
	var base_sz := clampi(int(round(min_dim * 0.034)), 20, 34)
	for p in _popups:
		var t := clampf(float(p["age"]) / float(p["duration"]), 0.0, 1.0)
		var alpha := 1.0 - pow(t, 1.6)
		var scale := float(p["scale"])
		var font_sz := int(round(float(base_sz) * scale))
		var text := String(p["text"])
		var col: Color = p["color"]
		var tw := font.get_string_size(text, HORIZONTAL_ALIGNMENT_CENTER, -1, font_sz).x
		var draw_pos: Vector2
		if p.has("fixed_screen_pos"):
			var fpos: Vector2 = p["fixed_screen_pos"]
			var min_x := rect.position.x + 12.0
			var max_x := maxf(min_x, rect.end.x - tw - 12.0)
			draw_pos = Vector2(
				clampf(fpos.x - tw * 0.5, min_x, max_x),
				fpos.y - 16.0 - 38.0 * t
			)
		else:
			var alt := float(p["altitude"])
			var lift := rect.size.y * 0.055 * t
			var pos_y := _alt_to_y(rect, alt) - orb_r * 1.15 - lift
			draw_pos = Vector2(cx + float(p["x_offset"]) - tw * 0.5, pos_y)

		draw_string(font, draw_pos + Vector2(0.0, 2.0), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_sz, Color(0.05, 0.015, 0.14, alpha * 0.74))
		draw_string(font, draw_pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_sz, Color(col.r, col.g, col.b, alpha))


func _draw_tap_prompt(orb_center: Vector2, orb_r: float, font: Font, min_dim: float) -> void:
	if _hint_alpha <= 0.01 or _active_challenge_key == "afk_ascent":
		return
	var pulse := 1.0 if _reduced_motion else (0.90 + 0.10 * sin(_elapsed * 1.3))
	var hint_text := "TAP TO CLIMB"
	var hint_size := clampi(int(round(min_dim * 0.032)), 20, 32)
	var str_w := font.get_string_size(hint_text, HORIZONTAL_ALIGNMENT_CENTER, -1, hint_size).x
	var hint_pos := Vector2(orb_center.x - str_w * 0.5, orb_center.y - orb_r - 40.0)
	draw_string(
		font,
		hint_pos + Vector2(0.0, 2.0),
		hint_text,
		HORIZONTAL_ALIGNMENT_LEFT,
		-1,
		hint_size,
		Color(0.50, 0.24, 0.46, _hint_alpha * pulse * 0.48)
	)
	draw_string(
		font,
		hint_pos,
		hint_text,
		HORIZONTAL_ALIGNMENT_LEFT,
		-1,
		hint_size,
		Color(0.72, 0.94, 0.98, _hint_alpha * pulse)
	)


func _draw_charge_bar(rect: Rect2, font: Font, min_dim: float) -> void:
	var bar_center_y := rect.position.y + rect.size.y * 0.895
	var bar_w := minf(rect.size.x * 0.76, 720.0)
	var bar_x := rect.position.x + (rect.size.x - bar_w) * 0.5
	var bar_h := 28.0
	var bar_top := bar_center_y - bar_h * 0.5
	var current_charge := clampi(int(floor(_charge + 0.0001)), 0, _max_charge)

	# Header micro-labels
	if font != null:
		var tracked_font := UIStyle.get_font_tracked()
		if tracked_font == null:
			tracked_font = font
		var micro_sz := clampi(int(round(min_dim * 0.025)), 18, 26)
		var label_y := bar_top - 12.0
		draw_string(
			tracked_font,
			Vector2(bar_x, label_y),
			"PULSE CHARGE",
			HORIZONTAL_ALIGNMENT_LEFT,
			-1,
			micro_sz,
			Color(0.84, 0.90, 1.0, 0.88)
		)
		var count_txt := "%d / %d" % [current_charge, _max_charge]
		var count_w := font.get_string_size(count_txt, HORIZONTAL_ALIGNMENT_RIGHT, -1, micro_sz).x
		var count_col := Color(0.94, 0.54, 0.62, 1.0) if _empty_charge_flash > 0.05 else Color(0.54, 0.88, 0.94, 0.94)
		draw_string(
			font,
			Vector2(bar_x + bar_w - count_w, label_y),
			count_txt,
			HORIZONTAL_ALIGNMENT_LEFT,
			-1,
			micro_sz,
			count_col
		)

		if _trampoline_level >= 1 and _perfect_bounces_total < 2 and _trampoline_impact_eta >= 0.0 and _trampoline_impact_eta <= 0.45:
			var cue_alpha := lerpf(0.20, 0.72, clampf(1.0 - (_trampoline_impact_eta / 0.45), 0.0, 1.0))
			var cue_txt := "TAP ON GOLD RING FOR PERFECT ×2"
			var cue_w := font.get_string_size(cue_txt, HORIZONTAL_ALIGNMENT_CENTER, -1, micro_sz).x
			draw_string(
				font,
				Vector2(bar_x + (bar_w - cue_w) * 0.5, label_y - float(micro_sz) - 8.0),
				cue_txt,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				micro_sz,
				Color(0.98, 0.86, 0.54, cue_alpha)
			)

		if _empty_charge_flash > 0.02:
			var warn_txt := "TAPS DISABLED (AFK TRIAL)" if _active_challenge_key == "afk_ascent" else "LAND TO RECHARGE"
			var warn_w := font.get_string_size(warn_txt, HORIZONTAL_ALIGNMENT_CENTER, -1, micro_sz).x
			var warn_y := minf(rect.end.y - 6.0, bar_top + bar_h + float(micro_sz) + 6.0)
			draw_string(
				font,
				Vector2(bar_x + (bar_w - warn_w) * 0.5, warn_y),
				warn_txt,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				micro_sz,
				Color(0.94, 0.54, 0.62, _empty_charge_flash)
			)

	# Outer container frame with gentle refill / empty-flash border feedback
	var frame_rect := Rect2(bar_x - 5.0, bar_top - 4.0, bar_w + 10.0, bar_h + 8.0)
	var border_col := Color(0.54, 0.34, 0.68, 0.55)
	if _empty_charge_flash > 0.02:
		border_col = border_col.lerp(Color(0.92, 0.46, 0.56, 0.92), _empty_charge_flash)
	elif _charge_refill_flash > 0.02:
		border_col = border_col.lerp(Color(0.48, 0.88, 0.94, 0.90), _charge_refill_flash)

	_bar_bg_style.bg_color = Color(0.07, 0.04, 0.15, 0.82)
	_bar_bg_style.border_color = border_col
	draw_style_box(_bar_bg_style, frame_rect)

	var cyan := Color(0.44, 0.84, 0.92, 0.90)
	var magenta := Color(0.88, 0.46, 0.74, 0.90)
	var empty_bg := Color(0.14, 0.07, 0.23, 0.88)
	var empty_border := Color(0.38, 0.24, 0.52, 0.48)

	if _max_charge <= 12:
		var gap := 6.0
		var cell_w := (bar_w - gap * float(_max_charge - 1)) / float(_max_charge)
		for i in range(_max_charge):
			var cx_pos := bar_x + float(i) * (cell_w + gap)
			var cell_rect := Rect2(cx_pos, bar_top, cell_w, bar_h)
			if i < current_charge:
				var frac := float(i) / maxf(1.0, float(_max_charge - 1))
				var fill_col := cyan.lerp(magenta, frac)
				if _charge_refill_flash > 0.02:
					fill_col = fill_col.lerp(Color(0.90, 0.96, 0.98, 1.0), _charge_refill_flash * 0.25)
				_cell_style.bg_color = fill_col
				_cell_style.border_color = fill_col.lightened(0.22)
			else:
				_cell_style.bg_color = empty_bg
				_cell_style.border_color = empty_border
			draw_style_box(_cell_style, cell_rect)
	else:
		# Smooth pastel aqua->rose progress bar with subtle tick dividers
		var full_rect := Rect2(bar_x, bar_top, bar_w, bar_h)
		_cell_style.bg_color = empty_bg
		_cell_style.border_color = empty_border
		draw_style_box(_cell_style, full_rect)

		var ratio := clampf(_charge / float(_max_charge), 0.0, 1.0)
		if ratio > 0.005:
			var fill_w := maxf(8.0, bar_w * ratio)
			var fill_rect := Rect2(bar_x, bar_top, fill_w, bar_h)
			var fill_col := cyan.lerp(magenta, ratio * 0.75)
			if _charge_refill_flash > 0.02:
				fill_col = fill_col.lerp(Color(0.90, 0.96, 0.98, 1.0), _charge_refill_flash * 0.25)
			_cell_style.bg_color = fill_col
			_cell_style.border_color = fill_col.lightened(0.20)
			draw_style_box(_cell_style, fill_rect)

		for i in range(1, _max_charge):
			var tx := bar_x + bar_w * (float(i) / float(_max_charge))
			draw_line(
				Vector2(tx, bar_top + 3.0),
				Vector2(tx, bar_top + bar_h - 3.0),
				Color(0.05, 0.02, 0.12, 0.55),
				1.5
			)

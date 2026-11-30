extends Control

const SAVE_PATH := "user://skyclimb_save.json"
const AUTOSAVE_INTERVAL_SEC := 10.0

var _sim: Node
var _audio: HarmonicAudio
var _arena: ArenaView
var _store_window: StoreWindow
var _backdrop_mat: ShaderMaterial

var _energy_label: Label
var _eps_label: Label
var _alt_label: Label
var _best_label: Label
var _zone_label: Label
var _zone_shards_divider: Label
var _shards_label: Label
var _sound_button: Button
var _reset_button: Button

var _store_button: Button
var _store_btn_normal: StyleBoxFlat
var _store_btn_hover: StyleBoxFlat
var _store_btn_pressed: StyleBoxFlat
var _store_badge: PanelContainer
var _store_badge_label: Label

var _reset_overlay: Control
var _autosave_timer: float = 0.0
var _last_energy_text: String = ""
var _last_store_notifications: int = -1
var _zone_mood: float = 0.0


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE

	_init_simulation()
	_init_audio()
	_build_ui()
	_load_game()
	_refresh_ui()
	if _sim != null:
		var init_hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(init_hud, 0.0)
		_sync_backdrop_uniforms(init_hud, 0.0)
	else:
		_sync_backdrop_uniforms({}, 0.0)


func get_sim() -> Node:
	return _sim


func get_store_window() -> StoreWindow:
	return _store_window


func open_store() -> void:
	if _store_window == null:
		return
	if _sim != null:
		_store_window.update_store(_sim.get_hud_snapshot(), _sim.get_upgrades(), _sim.get_prestige_upgrades())
	_store_window.open_store()


func close_store() -> void:
	if _store_window != null:
		_store_window.close_store()


func _init_simulation() -> void:
	if ClassDB.class_exists("IdleSim"):
		_sim = ClassDB.instantiate("IdleSim")
		_sim.name = "IdleSim"
		add_child(_sim)
	else:
		push_error("IdleSim GDExtension class is not registered!")


func _init_audio() -> void:
	_audio = HarmonicAudio.new()
	_audio.name = "HarmonicAudio"
	add_child(_audio)


func _build_ui() -> void:
	# 1. Full-screen altitude-reactive Vaporwave shader backdrop
	var backdrop := ColorRect.new()
	backdrop.name = "CosmicBackdrop"
	backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	backdrop.mouse_filter = Control.MOUSE_FILTER_IGNORE
	backdrop.color = Color(0.043, 0.02, 0.125, 1.0)
	var shader := load("res://shaders/cosmic_backdrop.gdshader") as Shader
	if shader != null:
		_backdrop_mat = ShaderMaterial.new()
		_backdrop_mat.shader = shader
		backdrop.material = _backdrop_mat
	add_child(backdrop)

	# 2. Safe portrait margins container
	var margin := MarginContainer.new()
	margin.name = "SafeMargin"
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	margin.add_theme_constant_override("margin_left", 32)
	margin.add_theme_constant_override("margin_right", 32)
	margin.add_theme_constant_override("margin_top", 36)
	margin.add_theme_constant_override("margin_bottom", 32)
	add_child(margin)

	var root_vbox := VBoxContainer.new()
	root_vbox.name = "MainLayout"
	root_vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root_vbox.add_theme_constant_override("separation", 14)
	margin.add_child(root_vbox)

	# 3. Compact Top Glass HUD Panel
	var hud_panel := _build_hud_panel()
	root_vbox.add_child(hud_panel)

	# 4. Full-Height SkyClimb Playfield (ArenaView)
	_arena = ArenaView.new()
	_arena.name = "ArenaView"
	_arena.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_arena.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_arena.playfield_tapped.connect(_on_playfield_tapped)
	root_vbox.add_child(_arena)

	# 5. Bottom Store Bar
	var store_bar := _build_store_bar()
	root_vbox.add_child(store_bar)

	# 6. Separate Frosted-Glass Store Window Overlay (hidden by default)
	_store_window = StoreWindow.new()
	_store_window.name = "StoreWindow"
	_store_window.upgrade_selected.connect(_on_upgrade_requested)
	_store_window.prestige_requested.connect(_on_prestige_requested)
	_store_window.prestige_upgrade_selected.connect(_on_prestige_upgrade_requested)
	add_child(_store_window)

	# 7. Reset Confirmation Overlay on top of everything (hidden initially)
	_reset_overlay = _build_reset_overlay()
	add_child(_reset_overlay)


func _build_hud_panel() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "HudPanel"
	var style := _make_glass_style(
		Color(0.085, 0.045, 0.165, 0.78),
		Color(0.84, 0.44, 0.72, 0.38),
		22,
		22,
		14
	)
	panel.add_theme_stylebox_override("panel", style)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 6)
	panel.add_child(vbox)

	# Header row
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 10)
	vbox.add_child(header)

	var title := Label.new()
	title.text = "S K Y   C L I M B"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.add_theme_font_size_override("font_size", 19)
	title.add_theme_color_override("font_color", Color(0.94, 0.70, 0.88, 0.92))
	header.add_child(title)

	_sound_button = _make_pill_button("SFX ON", Color(0.46, 0.84, 0.92, 0.60))
	_sound_button.pressed.connect(_on_sound_pressed)
	header.add_child(_sound_button)

	_reset_button = _make_pill_button("RESET", Color(0.88, 0.46, 0.70, 0.60))
	_reset_button.pressed.connect(_on_reset_pressed)
	header.add_child(_reset_button)

	# Center energy counter
	var energy_box := VBoxContainer.new()
	energy_box.add_theme_constant_override("separation", 0)
	vbox.add_child(energy_box)

	_energy_label = Label.new()
	_energy_label.name = "EnergyLabel"
	_energy_label.text = "0"
	_energy_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_energy_label.add_theme_font_size_override("font_size", 66)
	_energy_label.add_theme_color_override("font_color", Color(0.94, 0.97, 0.99, 1.0))
	_energy_label.add_theme_color_override("font_shadow_color", Color(0.82, 0.36, 0.66, 0.35))
	_energy_label.add_theme_constant_override("shadow_offset_x", 0)
	_energy_label.add_theme_constant_override("shadow_offset_y", 3)
	energy_box.add_child(_energy_label)

	var energy_caption := Label.new()
	energy_caption.text = "E N E R G Y"
	energy_caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	energy_caption.add_theme_font_size_override("font_size", 15)
	energy_caption.add_theme_color_override("font_color", Color(0.86, 0.72, 0.90, 0.76))
	energy_box.add_child(energy_caption)

	# Compact stats strip: EpsLabel • AltLabel • BestLabel
	var stats_row := HBoxContainer.new()
	stats_row.alignment = BoxContainer.ALIGNMENT_CENTER
	stats_row.add_theme_constant_override("separation", 16)
	vbox.add_child(stats_row)

	_eps_label = Label.new()
	_eps_label.name = "EpsLabel"
	_eps_label.text = "+0.0/s"
	_eps_label.add_theme_font_size_override("font_size", 21)
	_eps_label.add_theme_color_override("font_color", Color(0.50, 0.88, 0.94, 0.96))
	stats_row.add_child(_eps_label)

	stats_row.add_child(_make_stat_divider())

	_alt_label = Label.new()
	_alt_label.name = "AltLabel"
	_alt_label.text = "ALT 0.0m"
	_alt_label.add_theme_font_size_override("font_size", 21)
	_alt_label.add_theme_color_override("font_color", Color(0.94, 0.70, 0.88, 0.96))
	stats_row.add_child(_alt_label)

	stats_row.add_child(_make_stat_divider())

	_best_label = Label.new()
	_best_label.name = "BestLabel"
	_best_label.text = "BEST 0.0m"
	_best_label.add_theme_font_size_override("font_size", 21)
	_best_label.add_theme_color_override("font_color", Color.hex(0xFFD166FF))
	stats_row.add_child(_best_label)

	# Compact Zone & Shards row
	var zone_row := HBoxContainer.new()
	zone_row.name = "ZoneShardsRow"
	zone_row.alignment = BoxContainer.ALIGNMENT_CENTER
	zone_row.add_theme_constant_override("separation", 12)
	vbox.add_child(zone_row)

	_zone_label = Label.new()
	_zone_label.name = "ZoneLabel"
	_zone_label.text = "NEON GRID • 1.0x  (Next: 50m)"
	_zone_label.add_theme_font_size_override("font_size", 17)
	_zone_label.add_theme_color_override("font_color", Color(0.84, 0.78, 0.96, 0.92))
	zone_row.add_child(_zone_label)

	_zone_shards_divider = _make_stat_divider()
	_zone_shards_divider.visible = false
	zone_row.add_child(_zone_shards_divider)

	_shards_label = Label.new()
	_shards_label.name = "ShardsLabel"
	_shards_label.text = "★ 0 SHARDS"
	_shards_label.visible = false
	_shards_label.add_theme_font_size_override("font_size", 17)
	_shards_label.add_theme_color_override("font_color", Color(0.96, 0.78, 0.50, 0.98))
	zone_row.add_child(_shards_label)

	return panel


func _build_store_bar() -> CenterContainer:
	var bar := CenterContainer.new()
	bar.name = "StoreBar"
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE

	_store_button = Button.new()
	_store_button.name = "StoreButton"
	_store_button.custom_minimum_size = Vector2(360, 88)
	_store_button.focus_mode = Control.FOCUS_NONE
	_store_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_store_button.pressed.connect(open_store)

	_store_btn_normal = _make_glass_style(
		Color(0.09, 0.035, 0.19, 0.88),
		Color(0.95, 0.24, 0.68, 0.72),
		44,
		28,
		12
	)
	_store_btn_hover = _make_glass_style(
		Color(0.15, 0.06, 0.30, 0.95),
		Color(0.0, 0.96, 1.0, 0.92),
		44,
		28,
		12
	)
	_store_btn_pressed = _make_glass_style(
		Color(0.07, 0.025, 0.15, 0.98),
		Color(1.0, 0.32, 0.74, 0.95),
		44,
		28,
		12
	)
	_store_button.add_theme_stylebox_override("normal", _store_btn_normal)
	_store_button.add_theme_stylebox_override("hover", _store_btn_hover)
	_store_button.add_theme_stylebox_override("pressed", _store_btn_pressed)
	bar.add_child(_store_button)

	var content_center := CenterContainer.new()
	content_center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	content_center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_store_button.add_child(content_center)

	var hbox := HBoxContainer.new()
	hbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hbox.alignment = BoxContainer.ALIGNMENT_CENTER
	hbox.add_theme_constant_override("separation", 14)
	content_center.add_child(hbox)

	var store_lbl := Label.new()
	store_lbl.text = "S T O R E"
	store_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	store_lbl.add_theme_font_size_override("font_size", 28)
	store_lbl.add_theme_color_override("font_color", Color(0.92, 0.99, 1.0, 1.0))
	hbox.add_child(store_lbl)

	_store_badge = PanelContainer.new()
	_store_badge.name = "StoreBadge"
	_store_badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_store_badge.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_store_badge.visible = false
	var badge_style := StyleBoxFlat.new()
	badge_style.bg_color = Color(1.0, 0.18, 0.59, 0.98)
	badge_style.border_color = Color(1.0, 0.80, 0.92, 0.96)
	badge_style.border_width_left = 2
	badge_style.border_width_top = 2
	badge_style.border_width_right = 2
	badge_style.border_width_bottom = 2
	badge_style.corner_radius_top_left = 18
	badge_style.corner_radius_top_right = 18
	badge_style.corner_radius_bottom_right = 18
	badge_style.corner_radius_bottom_left = 18
	badge_style.content_margin_left = 12
	badge_style.content_margin_right = 12
	badge_style.content_margin_top = 2
	badge_style.content_margin_bottom = 2
	_store_badge.add_theme_stylebox_override("panel", badge_style)
	hbox.add_child(_store_badge)

	_store_badge_label = Label.new()
	_store_badge_label.name = "StoreBadgeLabel"
	_store_badge_label.text = "0"
	_store_badge_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_store_badge_label.add_theme_font_size_override("font_size", 20)
	_store_badge_label.add_theme_color_override("font_color", Color(1.0, 0.98, 1.0, 1.0))
	_store_badge.add_child(_store_badge_label)

	return bar


func _build_reset_overlay() -> Control:
	var overlay := ColorRect.new()
	overlay.name = "ResetOverlay"
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.color = Color(0.03, 0.01, 0.09, 0.78)
	overlay.mouse_filter = Control.MOUSE_FILTER_STOP
	overlay.visible = false

	var center := CenterContainer.new()
	center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.add_child(center)

	var modal := PanelContainer.new()
	modal.custom_minimum_size = Vector2(680, 0)
	modal.add_theme_stylebox_override("panel", _make_glass_style(
		Color(0.08, 0.03, 0.17, 0.95),
		Color(1.0, 0.26, 0.66, 0.72),
		22,
		32,
		28
	))
	center.add_child(modal)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 18)
	modal.add_child(vbox)

	var title := Label.new()
	title.text = "Reset SkyClimb?"
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	title.add_theme_font_size_override("font_size", 32)
	title.add_theme_color_override("font_color", Color(0.96, 0.96, 1.0, 1.0))
	vbox.add_child(title)

	var desc := Label.new()
	desc.text = "All Energy, Best Altitude, Sky Zones, Starlight Shards, Trampoline, Rockets, and Upgrades will return to initial state."
	desc.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	desc.add_theme_font_size_override("font_size", 21)
	desc.add_theme_color_override("font_color", Color(0.84, 0.72, 0.96, 0.88))
	vbox.add_child(desc)

	var btn_row := HBoxContainer.new()
	btn_row.alignment = BoxContainer.ALIGNMENT_CENTER
	btn_row.add_theme_constant_override("separation", 20)
	vbox.add_child(btn_row)

	var cancel_btn := _make_modal_button("Cancel", Color(0.11, 0.05, 0.24, 0.92), Color(0.0, 0.92, 1.0, 0.72))
	cancel_btn.pressed.connect(_on_reset_cancelled)
	btn_row.add_child(cancel_btn)

	var confirm_btn := _make_modal_button("Reset", Color(0.42, 0.08, 0.34, 0.95), Color(1.0, 0.28, 0.68, 0.92))
	confirm_btn.pressed.connect(_on_reset_confirmed)
	btn_row.add_child(confirm_btn)

	return overlay


func _make_stat_divider() -> Label:
	var lbl := Label.new()
	lbl.text = "•"
	lbl.add_theme_font_size_override("font_size", 18)
	lbl.add_theme_color_override("font_color", Color(0.82, 0.44, 0.84, 0.62))
	return lbl


func _make_glass_style(
	bg: Color,
	border: Color,
	radius: int,
	margin_x: int,
	margin_y: int
) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.border_width_left = 2
	s.border_width_top = 2
	s.border_width_right = 2
	s.border_width_bottom = 2
	s.corner_radius_top_left = radius
	s.corner_radius_top_right = radius
	s.corner_radius_bottom_right = radius
	s.corner_radius_bottom_left = radius
	s.content_margin_left = margin_x
	s.content_margin_right = margin_x
	s.content_margin_top = margin_y
	s.content_margin_bottom = margin_y
	return s


func _make_pill_button(label_text: String, border_col: Color) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.focus_mode = Control.FOCUS_NONE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_size_override("font_size", 16)
	btn.add_theme_color_override("font_color", Color(0.88, 0.94, 1.0, 0.95))
	btn.add_theme_color_override("font_hover_color", Color(1.0, 1.0, 1.0, 1.0))
	btn.add_theme_color_override("font_pressed_color", Color(0.75, 0.92, 1.0, 1.0))

	var normal := _make_glass_style(Color(0.10, 0.04, 0.20, 0.85), border_col, 12, 14, 6)
	var hover := _make_glass_style(Color(0.16, 0.07, 0.32, 0.94), border_col.lightened(0.2), 12, 14, 6)
	var pressed := _make_glass_style(Color(0.08, 0.03, 0.16, 0.98), border_col, 12, 14, 6)

	btn.add_theme_stylebox_override("normal", normal)
	btn.add_theme_stylebox_override("hover", hover)
	btn.add_theme_stylebox_override("pressed", pressed)
	return btn


func _make_modal_button(label_text: String, bg: Color, border: Color) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.custom_minimum_size = Vector2(200, 62)
	btn.focus_mode = Control.FOCUS_NONE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_size_override("font_size", 24)
	btn.add_theme_color_override("font_color", Color(0.96, 0.98, 1.0, 1.0))

	btn.add_theme_stylebox_override("normal", _make_glass_style(bg, border, 14, 24, 10))
	btn.add_theme_stylebox_override("hover", _make_glass_style(bg.lightened(0.1), border.lightened(0.15), 14, 24, 10))
	btn.add_theme_stylebox_override("pressed", _make_glass_style(bg.darkened(0.12), border, 14, 24, 10))
	return btn


func _process(delta: float) -> void:
	if _sim == null:
		return

	var dt := minf(delta, 0.1)
	var step_result: Dictionary = _sim.step_sim(dt)

	var landings: Array = step_result.get("landings", [])
	if not landings.is_empty():
		_arena.add_landings(landings)
		for landing in landings:
			var speed := float(landing.get("impact_speed", 10.0))
			var used_tramp := bool(landing.get("used_trampoline", false))
			var norm_pos := 0.35 if used_tramp else 0.15
			var speed_ratio := clampf(speed / 22.0, 0.4, 1.7)
			_audio.play_bounce(norm_pos, speed_ratio)

	var auto_pulses: Array = step_result.get("auto_pulses", [])
	if not auto_pulses.is_empty():
		for ap in auto_pulses:
			_arena.add_pulse(ap)
			if bool(ap.get("succeeded", false)):
				_audio.play_tap()

	var peaks: Array = step_result.get("peaks", [])
	if not peaks.is_empty():
		_arena.add_peaks(peaks)
		for peak in peaks:
			if bool(peak.get("is_new_record", false)):
				_audio.play_upgrade()

	var zone_unlocks: Array = step_result.get("zone_unlocks", [])
	if not zone_unlocks.is_empty():
		_arena.add_zone_unlocks(zone_unlocks)
		_audio.play_upgrade()

	var hud: Dictionary = _sim.get_hud_snapshot()
	_arena.update_state(hud, dt)
	_sync_backdrop_uniforms(hud, dt)
	_refresh_ui(hud)

	_autosave_timer += dt
	if _autosave_timer >= AUTOSAVE_INTERVAL_SEC:
		_autosave_timer = 0.0
		_save_game()


func _sync_backdrop_uniforms(hud: Dictionary = {}, dt: float = 0.0) -> void:
	if _backdrop_mat == null:
		return
	# Eye-comfort backdrop: horizon, sun, and perspective floor grid stay completely stationary
	# (ground_screens = 0.0 -> zero vertical bobbing or motion sickness), while the twilight sky
	# gently deepens with live altitude and distant pastel stars drift subtly with the camera.
	var live_alt := maxf(float(hud.get("altitude", 0.0)), 0.0)
	var alt_mood := clampf(log(1.0 + live_alt / 25.0) / log(1.0 + 1000000.0 / 25.0), 0.0, 1.0)
	var zone_idx := int(hud.get("zone_index", 0))
	var zone_floor := clampf(float(zone_idx) / 8.0, 0.0, 1.0) * 0.35
	var target_mood := clampf(maxf(alt_mood, zone_floor), 0.0, 1.0)
	if dt <= 0.0:
		_zone_mood = target_mood
	else:
		_zone_mood = lerpf(_zone_mood, target_mood, 1.0 - exp(-2.2 * dt))
	_backdrop_mat.set_shader_parameter("altitude_norm", _zone_mood)
	_backdrop_mat.set_shader_parameter("ground_screens", 0.0)
	_backdrop_mat.set_shader_parameter("parallax_scroll", _arena.get_parallax_scroll() if _arena != null else 0.0)


func _refresh_ui(hud: Dictionary = {}) -> void:
	if _sim == null:
		return

	if hud.is_empty():
		hud = _sim.get_hud_snapshot()

	var energy_text := String(hud.get("energy_formatted", "0"))
	if energy_text != _last_energy_text:
		_last_energy_text = energy_text
		_energy_label.text = energy_text

	_eps_label.text = String(hud.get("eps_formatted", "+0.0/s"))
	_alt_label.text = "ALT %s" % String(hud.get("altitude_formatted", "0.0m"))
	_best_label.text = "BEST %s" % String(hud.get("best_altitude_formatted", "0.0m"))

	var zone_name := String(hud.get("zone_name", "Neon Grid")).to_upper()
	var zone_mult := float(hud.get("zone_multiplier", 1.0))
	var next_zone_alt := float(hud.get("next_zone_altitude", -1.0))
	var next_zone_fmt := String(hud.get("next_zone_altitude_formatted", ""))
	if next_zone_alt >= 0.0 and not next_zone_fmt.is_empty():
		_zone_label.text = "%s • %.1fx  (Next: %s)" % [zone_name, zone_mult, next_zone_fmt]
	else:
		_zone_label.text = "%s • %.1fx  (MAX ZONE)" % [zone_name, zone_mult]

	var shards := int(hud.get("starlight_shards", 0))
	var prestige_count := int(hud.get("prestige_count", 0))
	var show_shards := shards > 0 or prestige_count > 0
	_shards_label.visible = show_shards
	_zone_shards_divider.visible = show_shards
	if show_shards:
		_shards_label.text = "★ %s SHARDS" % String(hud.get("starlight_shards_formatted", "0"))

	var notifications := int(hud.get("total_store_notifications", 0))
	if notifications != _last_store_notifications:
		_last_store_notifications = notifications
		_store_badge.visible = notifications > 0
		_store_badge_label.text = str(notifications)
		if notifications > 0:
			_store_btn_normal.bg_color = Color(0.08, 0.16, 0.26, 0.92)
			_store_btn_normal.border_color = Color(0.46, 0.86, 0.92, 0.88)
		else:
			_store_btn_normal.bg_color = Color(0.10, 0.05, 0.20, 0.86)
			_store_btn_normal.border_color = Color(0.84, 0.44, 0.72, 0.62)

	if _store_window != null and _store_window.is_open():
		_store_window.update_store(hud, _sim.get_upgrades(), _sim.get_prestige_upgrades())


func _on_playfield_tapped() -> void:
	if _sim == null:
		return
	var pulse: Dictionary = _sim.tap()
	_arena.add_pulse(pulse)
	if bool(pulse.get("succeeded", false)):
		_audio.play_tap()
	_refresh_ui()


func _on_upgrade_requested(upgrade_key: String) -> void:
	if _sim == null:
		return
	if _sim.buy_upgrade(upgrade_key):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _on_prestige_requested() -> void:
	if _sim == null:
		return
	var earned: int = _sim.trigger_prestige()
	if earned > 0:
		_audio.play_upgrade()
		_arena.clear_effects()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0)
		_sync_backdrop_uniforms(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _on_prestige_upgrade_requested(key: String) -> void:
	if _sim == null:
		return
	if _sim.buy_prestige_upgrade(key):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _on_sound_pressed() -> void:
	var muted := not _audio.is_muted()
	_audio.set_muted(muted)
	_sound_button.text = "MUTED" if muted else "SFX ON"


func _on_reset_pressed() -> void:
	_reset_overlay.visible = true


func _on_reset_cancelled() -> void:
	_reset_overlay.visible = false


func _on_reset_confirmed() -> void:
	_reset_overlay.visible = false
	if _sim != null:
		_sim.reset_sim()
		_arena.clear_effects()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0)
		_sync_backdrop_uniforms(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _save_game() -> void:
	if _sim == null:
		return
	var json_str: String = _sim.save_json()
	if json_str.is_empty():
		return
	var file := FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	if file != null:
		file.store_string(json_str)
		file.flush()


func _load_game() -> void:
	if _sim == null:
		return
	if not FileAccess.file_exists(SAVE_PATH):
		return
	var file := FileAccess.open(SAVE_PATH, FileAccess.READ)
	if file != null:
		var content := file.get_as_text()
		_sim.load_or_default_json(content)


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST or what == NOTIFICATION_APPLICATION_PAUSED:
		_save_game()

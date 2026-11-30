class_name SettingsWindow
extends Control

signal theme_selected(theme_id: int)
signal synth_selected(synth_id: int)
signal volume_changed(vol_linear: float)
signal haptics_toggled(enabled: bool)
signal ambient_toggled(enabled: bool)
signal orb_skin_selected(skin_key: String)
signal trail_style_selected(style_key: String)
signal supporter_purchase_requested()
signal supporter_restore_requested()
signal save_export_requested()
signal save_import_requested(code: String)
signal closed()

const THEME_NAMES := ["TWILIGHT", "SAKURA", "MINT", "AMBER"]
const SYNTH_NAMES := ["VAPOR SINE", "LO-FI RHODES", "DREAM PAD"]

var _ui_built: bool = false
var _active_theme: int = 0
var _active_synth: int = 0
var _volume_linear: float = 0.85
var _haptics_enabled: bool = true
var _ambient_enabled: bool = true

var _backdrop: ColorRect
var _theme_buttons: Array[Button] = []
var _synth_buttons: Array[Button] = []
var _vol_label: Label
var _vol_slider: HSlider
var _haptics_button: Button
var _ambient_button: Button
var _orb_skin_grid: GridContainer
var _orb_skin_buttons: Array[Dictionary] = []
var _trail_style_grid: GridContainer
var _trail_style_buttons: Array[Dictionary] = []
var _stats_label: Label
var _save_code_input: LineEdit
var _backup_status_label: Label
var _supporter_button: Button
var _supporter_restore_button: Button
var _supporter_status_label: Label

var _pill_active_style: StyleBoxFlat
var _pill_inactive_style: StyleBoxFlat
var _pill_gold_style: StyleBoxFlat
var _pill_locked_style: StyleBoxFlat


func _ready() -> void:
	_ensure_ui()
	visible = false


func _ensure_ui() -> void:
	if _ui_built:
		return
	_ui_built = true

	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	visible = false

	_backdrop = ColorRect.new()
	_backdrop.name = "SettingsBackdrop"
	_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_backdrop.color = Color(0.04, 0.01, 0.10, 0.78)
	_backdrop.mouse_filter = Control.MOUSE_FILTER_STOP
	_backdrop.gui_input.connect(_on_backdrop_gui_input)
	add_child(_backdrop)

	var modal := PanelContainer.new()
	modal.name = "SettingsModalPanel"
	modal.mouse_filter = Control.MOUSE_FILTER_STOP
	modal.anchor_left = 0.06
	modal.anchor_right = 0.94
	modal.anchor_top = 0.10
	modal.anchor_bottom = 0.90
	modal.offset_left = 0.0
	modal.offset_right = 0.0
	modal.offset_top = 0.0
	modal.offset_bottom = 0.0
	modal.add_theme_stylebox_override("panel", _make_box_style(
		Color(0.085, 0.045, 0.175, 0.96),
		Color(0.54, 0.88, 0.94, 0.62),
		26,
		24,
		22
	))
	add_child(modal)

	var root_vbox := VBoxContainer.new()
	root_vbox.add_theme_constant_override("separation", 14)
	modal.add_child(root_vbox)

	# Header
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 12)
	root_vbox.add_child(header)

	var title := Label.new()
	title.text = "S E T T I N G S   &   S T A T S"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.add_theme_font_size_override("font_size", 24)
	title.add_theme_color_override("font_color", Color(0.96, 0.94, 1.0, 1.0))
	header.add_child(title)

	var close_btn := Button.new()
	close_btn.name = "CloseSettingsButton"
	close_btn.text = "✕"
	close_btn.custom_minimum_size = Vector2(50, 50)
	close_btn.focus_mode = Control.FOCUS_NONE
	close_btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	close_btn.add_theme_font_size_override("font_size", 22)
	close_btn.add_theme_color_override("font_color", Color(1.0, 0.90, 0.96, 1.0))
	close_btn.add_theme_stylebox_override("normal", _make_box_style(Color(0.14, 0.05, 0.24, 0.92), Color(0.92, 0.46, 0.74, 0.75), 14, 0, 0))
	close_btn.add_theme_stylebox_override("hover", _make_box_style(Color(0.24, 0.08, 0.36, 0.96), Color(0.98, 0.60, 0.84, 0.95), 14, 0, 0))
	close_btn.add_theme_stylebox_override("pressed", _make_box_style(Color(0.10, 0.03, 0.18, 0.98), Color(0.92, 0.46, 0.74, 0.85), 14, 0, 0))
	close_btn.pressed.connect(close_settings)
	header.add_child(close_btn)

	_pill_active_style = _make_box_style(Color(0.09, 0.24, 0.34, 0.96), Color(0.48, 0.88, 0.94, 0.92), 12, 10, 8)
	_pill_inactive_style = _make_box_style(Color(0.09, 0.04, 0.19, 0.82), Color(0.48, 0.30, 0.66, 0.46), 12, 10, 8)
	_pill_gold_style = _make_box_style(Color(0.24, 0.12, 0.32, 0.96), Color(0.96, 0.78, 0.50, 0.92), 12, 12, 8)
	_pill_locked_style = _make_box_style(Color(0.07, 0.03, 0.14, 0.72), Color(0.36, 0.22, 0.50, 0.36), 12, 10, 8)

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	root_vbox.add_child(scroll)

	var content := VBoxContainer.new()
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override("separation", 14)
	scroll.add_child(content)

	# 1. Lo-Fi Theme Picker
	var theme_card := _make_section_card("LO-FI COLOR PALETTE")
	content.add_child(theme_card)
	var theme_row := HBoxContainer.new()
	theme_row.add_theme_constant_override("separation", 8)
	theme_card.get_child(0).add_child(theme_row)
	for i in range(THEME_NAMES.size()):
		var btn := _make_option_button("ThemeBtn%d" % i, THEME_NAMES[i])
		var idx := i
		btn.pressed.connect(func() -> void: set_active_theme(idx, true))
		theme_row.add_child(btn)
		_theme_buttons.append(btn)

	# 2. Synth Instrument Picker
	var synth_card := _make_section_card("HARMONIC SYNTH PACK")
	content.add_child(synth_card)
	var synth_row := HBoxContainer.new()
	synth_row.add_theme_constant_override("separation", 8)
	synth_card.get_child(0).add_child(synth_row)
	for i in range(SYNTH_NAMES.size()):
		var btn := _make_option_button("SynthBtn%d" % i, SYNTH_NAMES[i])
		var idx := i
		btn.pressed.connect(func() -> void: set_active_synth(idx, true))
		synth_row.add_child(btn)
		_synth_buttons.append(btn)

	# 2b. Orb Skin Picker (2x3 Grid)
	var skin_card := _make_section_card("ORB SKIN (EARNED COSMETICS)")
	content.add_child(skin_card)
	_orb_skin_grid = GridContainer.new()
	_orb_skin_grid.name = "OrbSkinGrid"
	_orb_skin_grid.columns = 3
	_orb_skin_grid.add_theme_constant_override("h_separation", 8)
	_orb_skin_grid.add_theme_constant_override("v_separation", 8)
	skin_card.get_child(0).add_child(_orb_skin_grid)

	# 2c. Harmonic Trail Style Picker (2x2 Grid)
	var trail_card := _make_section_card("HARMONIC TRAIL STYLE")
	content.add_child(trail_card)
	_trail_style_grid = GridContainer.new()
	_trail_style_grid.name = "TrailStyleGrid"
	_trail_style_grid.columns = 2
	_trail_style_grid.add_theme_constant_override("h_separation", 8)
	_trail_style_grid.add_theme_constant_override("v_separation", 8)
	trail_card.get_child(0).add_child(_trail_style_grid)

	# 3. Audio Volume & Mobile Haptics
	var audio_card := _make_section_card("AUDIO & HAPTICS")
	content.add_child(audio_card)
	var audio_vbox: VBoxContainer = audio_card.get_child(0)

	var vol_row := HBoxContainer.new()
	vol_row.add_theme_constant_override("separation", 12)
	audio_vbox.add_child(vol_row)

	_vol_label = Label.new()
	_vol_label.text = "SFX VOLUME: 85%"
	_vol_label.custom_minimum_size = Vector2(180, 0)
	_vol_label.add_theme_font_size_override("font_size", 17)
	_vol_label.add_theme_color_override("font_color", Color(0.86, 0.94, 1.0, 0.94))
	vol_row.add_child(_vol_label)

	_vol_slider = HSlider.new()
	_vol_slider.name = "VolumeSlider"
	_vol_slider.min_value = 0.0
	_vol_slider.max_value = 1.0
	_vol_slider.step = 0.05
	_vol_slider.value = _volume_linear
	_vol_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_vol_slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_vol_slider.value_changed.connect(_on_volume_slider_changed)
	vol_row.add_child(_vol_slider)

	_haptics_button = _make_option_button("HapticsToggleButton", "HAPTICS: ON (Perfects & Slams)")
	_haptics_button.pressed.connect(_on_haptics_pressed)
	audio_vbox.add_child(_haptics_button)

	_ambient_button = _make_option_button("AmbientToggleButton", "AMBIENT PAD: ON (Lo-Fi Drone)")
	_ambient_button.pressed.connect(_on_ambient_pressed)
	audio_vbox.add_child(_ambient_button)

	# 4. Lifetime Stats Card
	var stats_card := _make_section_card("LIFETIME JOURNEY STATS")
	content.add_child(stats_card)
	_stats_label = Label.new()
	_stats_label.name = "LifetimeStatsLabel"
	_stats_label.text = "Playtime: 0m"
	_stats_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_stats_label.add_theme_font_size_override("font_size", 17)
	_stats_label.add_theme_color_override("font_color", Color(0.88, 0.84, 0.98, 0.92))
	stats_card.get_child(0).add_child(_stats_label)

	# 5. Save Backup (Export / Import Base64)
	var backup_card := _make_section_card("CLOUD-FREE SAVE BACKUP (BASE64)")
	content.add_child(backup_card)
	var backup_vbox: VBoxContainer = backup_card.get_child(0)

	_save_code_input = LineEdit.new()
	_save_code_input.name = "SaveCodeInput"
	_save_code_input.placeholder_text = "Export to copy save code, or paste backup code here..."
	_save_code_input.custom_minimum_size = Vector2(0, 44)
	_save_code_input.add_theme_font_size_override("font_size", 15)
	_save_code_input.add_theme_color_override("font_color", Color(0.92, 0.98, 1.0, 1.0))
	_save_code_input.add_theme_stylebox_override("normal", _make_box_style(Color(0.06, 0.03, 0.14, 0.94), Color(0.46, 0.72, 0.86, 0.56), 10, 12, 6))
	backup_vbox.add_child(_save_code_input)

	var backup_row := HBoxContainer.new()
	backup_row.add_theme_constant_override("separation", 10)
	backup_vbox.add_child(backup_row)

	var export_btn := _make_option_button("ExportSaveButton", "EXPORT & COPY")
	export_btn.add_theme_stylebox_override("normal", _pill_active_style)
	export_btn.add_theme_stylebox_override("hover", _pill_active_style)
	export_btn.add_theme_stylebox_override("pressed", _pill_active_style)
	export_btn.pressed.connect(func() -> void: save_export_requested.emit())
	backup_row.add_child(export_btn)

	var import_btn := _make_option_button("ImportSaveButton", "IMPORT CODE")
	import_btn.add_theme_stylebox_override("normal", _pill_gold_style)
	import_btn.add_theme_stylebox_override("hover", _pill_gold_style)
	import_btn.add_theme_stylebox_override("pressed", _pill_gold_style)
	import_btn.pressed.connect(func() -> void: save_import_requested.emit(_save_code_input.text.strip_edges()))
	backup_row.add_child(import_btn)

	_backup_status_label = Label.new()
	_backup_status_label.name = "BackupStatusLabel"
	_backup_status_label.text = ""
	_backup_status_label.add_theme_font_size_override("font_size", 15)
	_backup_status_label.add_theme_color_override("font_color", Color(0.56, 0.94, 0.84, 0.95))
	backup_vbox.add_child(_backup_status_label)

	# 6. Cosmic Supporter Pack Card (Ethical one-time entitlement)
	var sup_card := _make_section_card("★ COSMIC SUPPORTER PACK")
	content.add_child(sup_card)
	var sup_vbox: VBoxContainer = sup_card.get_child(0)

	var sup_desc := Label.new()
	sup_desc.text = "One-time thank-you pack: +1 Permanent Lab Slot • 24h & Ad-Free 2× Offline Earnings • Instant access to all 6 Orb Skins & 4 Trail Styles."
	sup_desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sup_desc.add_theme_font_size_override("font_size", 15)
	sup_desc.add_theme_color_override("font_color", Color(0.88, 0.86, 0.98, 0.90))
	sup_vbox.add_child(sup_desc)

	var sup_row := HBoxContainer.new()
	sup_row.add_theme_constant_override("separation", 10)
	sup_vbox.add_child(sup_row)

	_supporter_button = _make_option_button("SupporterPackButton", "UNLOCK SUPPORTER PACK ★")
	_supporter_button.custom_minimum_size = Vector2(0, 48)
	_supporter_button.add_theme_stylebox_override("normal", _pill_gold_style)
	_supporter_button.add_theme_stylebox_override("hover", _pill_gold_style)
	_supporter_button.add_theme_stylebox_override("pressed", _pill_gold_style)
	_supporter_button.add_theme_stylebox_override("disabled", _pill_active_style)
	_supporter_button.add_theme_color_override("font_color", Color(0.99, 0.94, 0.78, 1.0))
	_supporter_button.add_theme_color_override("font_disabled_color", Color(0.90, 0.99, 0.98, 1.0))
	_supporter_button.pressed.connect(func() -> void:
		if not _supporter_button.disabled:
			supporter_purchase_requested.emit()
	)
	sup_row.add_child(_supporter_button)

	_supporter_restore_button = _make_option_button("RestorePurchasesButton", "RESTORE")
	_supporter_restore_button.size_flags_horizontal = Control.SIZE_SHRINK_END
	_supporter_restore_button.custom_minimum_size = Vector2(126, 48)
	_supporter_restore_button.add_theme_stylebox_override("normal", _pill_inactive_style)
	_supporter_restore_button.add_theme_stylebox_override("hover", _pill_active_style)
	_supporter_restore_button.add_theme_stylebox_override("pressed", _pill_active_style)
	_supporter_restore_button.add_theme_color_override("font_color", Color(0.86, 0.90, 0.98, 0.92))
	_supporter_restore_button.pressed.connect(func() -> void: supporter_restore_requested.emit())
	sup_row.add_child(_supporter_restore_button)

	_supporter_status_label = Label.new()
	_supporter_status_label.name = "SupporterStatusLabel"
	_supporter_status_label.text = ""
	_supporter_status_label.add_theme_font_size_override("font_size", 14)
	_supporter_status_label.add_theme_color_override("font_color", Color(0.56, 0.96, 0.84, 0.95))
	sup_vbox.add_child(_supporter_status_label)

	_refresh_option_styles()


func _make_section_card(heading: String) -> PanelContainer:
	var panel := PanelContainer.new()
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", _make_box_style(
		Color(0.11, 0.055, 0.22, 0.88),
		Color(0.58, 0.38, 0.78, 0.48),
		18,
		18,
		14
	))
	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 10)
	panel.add_child(vbox)

	var lbl := Label.new()
	lbl.text = heading
	lbl.add_theme_font_size_override("font_size", 16)
	lbl.add_theme_color_override("font_color", Color(0.96, 0.82, 0.58, 0.94))
	vbox.add_child(lbl)
	return panel


func _make_option_button(node_name: String, label_text: String) -> Button:
	var btn := Button.new()
	btn.name = node_name
	btn.text = label_text
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn.custom_minimum_size = Vector2(0, 44)
	btn.focus_mode = Control.FOCUS_NONE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_size_override("font_size", 15)
	return btn


func _make_box_style(bg: Color, border: Color, radius: int, mx: int, my: int) -> StyleBoxFlat:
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
	s.content_margin_left = mx
	s.content_margin_right = mx
	s.content_margin_top = my
	s.content_margin_bottom = my
	return s


func open_settings() -> void:
	_ensure_ui()
	_backup_status_label.text = ""
	visible = true


func close_settings() -> void:
	_ensure_ui()
	if visible:
		visible = false
		closed.emit()


func is_open() -> bool:
	return visible


func set_active_theme(theme_id: int, emit_sig: bool = false) -> void:
	_ensure_ui()
	_active_theme = clampi(theme_id, 0, THEME_NAMES.size() - 1)
	_refresh_option_styles()
	if emit_sig:
		theme_selected.emit(_active_theme)


func get_active_theme() -> int:
	return _active_theme


func set_active_synth(synth_id: int, emit_sig: bool = false) -> void:
	_ensure_ui()
	_active_synth = clampi(synth_id, 0, SYNTH_NAMES.size() - 1)
	_refresh_option_styles()
	if emit_sig:
		synth_selected.emit(_active_synth)


func get_active_synth() -> int:
	return _active_synth


func set_volume_linear(vol: float) -> void:
	_ensure_ui()
	_volume_linear = clampf(vol, 0.0, 1.0)
	_vol_slider.set_value_no_signal(_volume_linear)
	_vol_label.text = "SFX VOLUME: %d%%" % int(round(_volume_linear * 100.0))


func set_haptics_enabled(enabled: bool) -> void:
	_ensure_ui()
	_haptics_enabled = enabled
	_refresh_option_styles()


func set_ambient_enabled(enabled: bool) -> void:
	_ensure_ui()
	_ambient_enabled = enabled
	_refresh_option_styles()


func is_ambient_enabled() -> bool:
	return _ambient_enabled


func set_export_code(code: String, status_msg: String) -> void:
	_ensure_ui()
	_save_code_input.text = code
	_backup_status_label.text = status_msg


func set_backup_status(status_msg: String, is_ok: bool) -> void:
	_ensure_ui()
	_backup_status_label.text = status_msg
	_backup_status_label.add_theme_color_override(
		"font_color",
		Color(0.56, 0.96, 0.80, 0.96) if is_ok else Color(0.98, 0.56, 0.64, 0.96)
	)


func update_stats(hud: Dictionary) -> void:
	_ensure_ui()
	if hud.is_empty():
		return
	var secs := int(float(hud.get("total_playtime_secs", 0.0)))
	var hrs := int(secs / 3600)
	var mins := int((secs % 3600) / 60)
	var rem_s := secs % 60
	var time_str := ("%dh %dm" % [hrs, mins]) if hrs > 0 else ("%dm %ds" % [mins, rem_s])
	_stats_label.text = (
		"Playtime: %s   •   Best Alt: %s\n"
		+ "Lifetime Energy: %s ⚡   •   Bounces: %d\n"
		+ "Perfect Bounces: %d   •   Sky Rings: %d\n"
		+ "Horizon Shifts: %d   •   Cosmic Folds: %d\n"
		+ "Daily Mastery: +%d%%   •   Bounties: %d (+%d%%)\n"
		+ "Constellations: %d/%d   •   Research: %d/%d\n"
		+ "Challenges: %d/%d   •   Beacon: %d/%d"
	) % [
		time_str,
		String(hud.get("best_altitude_formatted", "0.0m")),
		String(hud.get("total_energy_formatted", "0")),
		int(hud.get("lifetime_bounces", hud.get("total_bounces", 0))),
		int(hud.get("perfect_bounces_total", 0)),
		int(hud.get("total_rings_collected", 0)),
		int(hud.get("lifetime_prestiges", hud.get("prestige_count", 0))),
		int(hud.get("cosmic_fold_count", 0)),
		int(hud.get("daily_mastery_bonus_pct", 0)),
		int(hud.get("bounties_completed_total", 0)),
		int(hud.get("bounty_mastery_bonus_pct", 0)),
		int(hud.get("unlocked_constellation_count", 0)),
		int(hud.get("total_constellation_count", 6)),
		int(hud.get("completed_research_count", 0)),
		int(hud.get("total_research_count", 10)),
		int(hud.get("completed_challenge_count", 0)),
		int(hud.get("total_challenge_count", 6)),
		int(hud.get("astral_beacon_stage", 0)),
		int(hud.get("astral_beacon_max_stage", 5)),
	]
	update_supporter_status(bool(hud.get("supporter_pack_owned", false)))


func update_cosmetics(skins: Array, trails: Array) -> void:
	_ensure_ui()
	while _orb_skin_buttons.size() < skins.size():
		var idx := _orb_skin_buttons.size()
		var btn := _make_option_button("OrbSkinBtn%d" % idx, "")
		btn.custom_minimum_size = Vector2(0, 54)
		btn.add_theme_font_size_override("font_size", 13)
		btn.pressed.connect(func() -> void: _on_orb_skin_btn_pressed(idx))
		_orb_skin_grid.add_child(btn)
		_orb_skin_buttons.append({"key": "", "unlocked": false, "btn": btn})
	for i in range(skins.size()):
		var s: Dictionary = skins[i]
		var entry: Dictionary = _orb_skin_buttons[i]
		var key := String(s.get("key", ""))
		var unlocked := bool(s.get("unlocked", false))
		var equipped := bool(s.get("equipped", false))
		entry["key"] = key
		entry["unlocked"] = unlocked
		var btn: Button = entry["btn"]
		if unlocked:
			btn.text = ("★ " if equipped else "") + String(s.get("name", ""))
			btn.disabled = false
			btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
			var st := _pill_active_style if equipped else _pill_inactive_style
			btn.add_theme_stylebox_override("normal", st)
			btn.add_theme_stylebox_override("hover", _pill_active_style)
			btn.add_theme_stylebox_override("pressed", _pill_active_style)
			btn.add_theme_color_override("font_color", Color(0.96, 0.99, 1.0, 1.0) if equipped else Color(0.84, 0.80, 0.96, 0.92))
		else:
			btn.text = "🔒 %s\n%s" % [String(s.get("name", "")), String(s.get("unlock_hint", ""))]
			btn.disabled = true
			btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
			btn.add_theme_stylebox_override("disabled", _pill_locked_style)
			btn.add_theme_color_override("font_disabled_color", Color(0.62, 0.56, 0.74, 0.78))

	while _trail_style_buttons.size() < trails.size():
		var idx := _trail_style_buttons.size()
		var btn := _make_option_button("TrailStyleBtn%d" % idx, "")
		btn.custom_minimum_size = Vector2(0, 52)
		btn.add_theme_font_size_override("font_size", 14)
		btn.pressed.connect(func() -> void: _on_trail_style_btn_pressed(idx))
		_trail_style_grid.add_child(btn)
		_trail_style_buttons.append({"key": "", "unlocked": false, "btn": btn})
	for i in range(trails.size()):
		var t: Dictionary = trails[i]
		var entry: Dictionary = _trail_style_buttons[i]
		var key := String(t.get("key", ""))
		var unlocked := bool(t.get("unlocked", false))
		var equipped := bool(t.get("equipped", false))
		entry["key"] = key
		entry["unlocked"] = unlocked
		var btn: Button = entry["btn"]
		if unlocked:
			btn.text = ("★ " if equipped else "") + String(t.get("name", ""))
			btn.disabled = false
			btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
			var st := _pill_gold_style if equipped else _pill_inactive_style
			btn.add_theme_stylebox_override("normal", st)
			btn.add_theme_stylebox_override("hover", _pill_gold_style)
			btn.add_theme_stylebox_override("pressed", _pill_gold_style)
			btn.add_theme_color_override("font_color", Color(0.99, 0.94, 0.78, 1.0) if equipped else Color(0.84, 0.80, 0.96, 0.92))
		else:
			btn.text = "🔒 %s • %s" % [String(t.get("name", "")), String(t.get("unlock_hint", ""))]
			btn.disabled = true
			btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
			btn.add_theme_stylebox_override("disabled", _pill_locked_style)
			btn.add_theme_color_override("font_disabled_color", Color(0.62, 0.56, 0.74, 0.78))


func update_supporter_status(owned: bool, status_msg: String = "") -> void:
	_ensure_ui()
	if owned:
		_supporter_button.text = "★ SUPPORTER ACTIVE ★"
		_supporter_button.disabled = true
		_supporter_button.mouse_default_cursor_shape = Control.CURSOR_ARROW
	else:
		_supporter_button.text = "UNLOCK SUPPORTER PACK ★"
		_supporter_button.disabled = false
		_supporter_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	if not status_msg.is_empty():
		_supporter_status_label.text = status_msg


func get_orb_skin_button_count() -> int:
	_ensure_ui()
	return _orb_skin_buttons.size()


func get_trail_style_button_count() -> int:
	_ensure_ui()
	return _trail_style_buttons.size()


func _on_orb_skin_btn_pressed(idx: int) -> void:
	if idx >= 0 and idx < _orb_skin_buttons.size():
		var entry: Dictionary = _orb_skin_buttons[idx]
		if bool(entry.get("unlocked", false)):
			var key := String(entry.get("key", ""))
			if not key.is_empty():
				orb_skin_selected.emit(key)


func _on_trail_style_btn_pressed(idx: int) -> void:
	if idx >= 0 and idx < _trail_style_buttons.size():
		var entry: Dictionary = _trail_style_buttons[idx]
		if bool(entry.get("unlocked", false)):
			var key := String(entry.get("key", ""))
			if not key.is_empty():
				trail_style_selected.emit(key)


func _refresh_option_styles() -> void:
	if not _ui_built:
		return
	for i in range(_theme_buttons.size()):
		var active := (i == _active_theme)
		var btn := _theme_buttons[i]
		btn.add_theme_stylebox_override("normal", _pill_active_style if active else _pill_inactive_style)
		btn.add_theme_stylebox_override("hover", _pill_active_style)
		btn.add_theme_stylebox_override("pressed", _pill_active_style)
		btn.add_theme_color_override("font_color", Color(0.94, 0.99, 1.0, 1.0) if active else Color(0.76, 0.70, 0.88, 0.84))

	for i in range(_synth_buttons.size()):
		var active := (i == _active_synth)
		var btn := _synth_buttons[i]
		btn.add_theme_stylebox_override("normal", _pill_gold_style if active else _pill_inactive_style)
		btn.add_theme_stylebox_override("hover", _pill_gold_style)
		btn.add_theme_stylebox_override("pressed", _pill_gold_style)
		btn.add_theme_color_override("font_color", Color(0.99, 0.92, 0.72, 1.0) if active else Color(0.76, 0.70, 0.88, 0.84))

	_haptics_button.text = "HAPTICS: ON (Perfects & Slams)" if _haptics_enabled else "HAPTICS: OFF"
	_haptics_button.add_theme_stylebox_override("normal", _pill_active_style if _haptics_enabled else _pill_inactive_style)
	_haptics_button.add_theme_stylebox_override("hover", _pill_active_style)
	_haptics_button.add_theme_stylebox_override("pressed", _pill_active_style)
	_haptics_button.add_theme_color_override("font_color", Color(0.94, 0.99, 1.0, 1.0) if _haptics_enabled else Color(0.76, 0.70, 0.88, 0.84))

	_ambient_button.text = "AMBIENT PAD: ON (Lo-Fi Drone)" if _ambient_enabled else "AMBIENT PAD: OFF"
	_ambient_button.add_theme_stylebox_override("normal", _pill_active_style if _ambient_enabled else _pill_inactive_style)
	_ambient_button.add_theme_stylebox_override("hover", _pill_active_style)
	_ambient_button.add_theme_stylebox_override("pressed", _pill_active_style)
	_ambient_button.add_theme_color_override("font_color", Color(0.94, 0.99, 1.0, 1.0) if _ambient_enabled else Color(0.76, 0.70, 0.88, 0.84))


func _on_volume_slider_changed(val: float) -> void:
	_volume_linear = clampf(val, 0.0, 1.0)
	_vol_label.text = "SFX VOLUME: %d%%" % int(round(_volume_linear * 100.0))
	volume_changed.emit(_volume_linear)


func _on_haptics_pressed() -> void:
	_haptics_enabled = not _haptics_enabled
	_refresh_option_styles()
	haptics_toggled.emit(_haptics_enabled)


func _on_ambient_pressed() -> void:
	_ambient_enabled = not _ambient_enabled
	_refresh_option_styles()
	ambient_toggled.emit(_ambient_enabled)


func _on_backdrop_gui_input(event: InputEvent) -> void:
	if not visible or event.device == -1:
		return
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_LEFT and mb.pressed:
			close_settings()
			_backdrop.accept_event()
	elif event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		if st.pressed:
			close_settings()
			_backdrop.accept_event()


func _unhandled_input(event: InputEvent) -> void:
	if visible and event.is_action_pressed("ui_cancel"):
		close_settings()
		get_viewport().set_input_as_handled()

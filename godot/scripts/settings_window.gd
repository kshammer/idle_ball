class_name SettingsWindow
extends Control

signal theme_selected(theme_id: int)
signal synth_selected(synth_id: int)
signal volume_changed(vol_linear: float)
signal haptics_toggled(enabled: bool)
signal ambient_toggled(enabled: bool)
signal reduced_motion_toggled(enabled: bool)
signal orb_skin_selected(skin_key: String)
signal trail_style_selected(style_key: String)
signal supporter_purchase_requested()
signal supporter_restore_requested()
signal save_export_requested()
signal save_import_requested(code: String)
signal closed()

const UIStyle := preload("res://scripts/ui_style.gd")
const SmoothScroll := preload("res://scripts/smooth_scroll_container.gd")
const THEME_NAMES := ["TWILIGHT", "SAKURA", "MINT", "AMBER"]
const SYNTH_NAMES := ["VAPOR SINE", "LO-FI RHODES", "DREAM PAD"]

var _ui_built: bool = false
var _active_theme: int = 0
var _active_synth: int = 0
var _volume_linear: float = 0.85
var _haptics_enabled: bool = true
var _ambient_enabled: bool = true
var _reduced_motion: bool = true

var _backdrop: ColorRect
var _modal_panel: PanelContainer
var _modal_style: StyleBoxFlat
var _section_styles: Array[StyleBoxFlat] = []
var _theme_buttons: Array[Button] = []
var _synth_buttons: Array[Button] = []
var _vol_label: Label
var _vol_slider: HSlider
var _haptics_button: Button
var _ambient_button: Button
var _reduced_motion_button: Button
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
var _pill_active_hover: StyleBoxFlat
var _pill_active_pressed: StyleBoxFlat
var _pill_inactive_style: StyleBoxFlat
var _pill_inactive_hover: StyleBoxFlat
var _pill_inactive_pressed: StyleBoxFlat
var _pill_gold_style: StyleBoxFlat
var _pill_gold_hover: StyleBoxFlat
var _pill_gold_pressed: StyleBoxFlat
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

	var pal := UIStyle.get_palette(_active_theme)

	_backdrop = ColorRect.new()
	_backdrop.name = "SettingsBackdrop"
	_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_backdrop.color = Color(0.035, 0.015, 0.095, 0.80)
	_backdrop.mouse_filter = Control.MOUSE_FILTER_STOP
	_backdrop.gui_input.connect(_on_backdrop_gui_input)
	add_child(_backdrop)

	_modal_panel = PanelContainer.new()
	_modal_panel.name = "SettingsModalPanel"
	_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_modal_panel.anchor_left = 0.035
	_modal_panel.anchor_right = 0.965
	_modal_panel.anchor_top = 0.045
	_modal_panel.anchor_bottom = 0.955
	_modal_panel.offset_left = 0.0
	_modal_panel.offset_right = 0.0
	_modal_panel.offset_top = 0.0
	_modal_panel.offset_bottom = 0.0
	_modal_style = UIStyle.make_glass_style(
		pal["panel_bg"],
		pal["border"],
		28,
		26,
		24
	)
	_modal_style.shadow_color = Color(0.02, 0.0, 0.08, 0.60)
	_modal_style.shadow_size = 24
	_modal_panel.add_theme_stylebox_override("panel", _modal_style)
	add_child(_modal_panel)

	var root_vbox := VBoxContainer.new()
	root_vbox.add_theme_constant_override("separation", 16)
	_modal_panel.add_child(root_vbox)

	# Header
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 14)
	root_vbox.add_child(header)

	var title := Label.new()
	title.text = "SETTINGS & STATS"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", 34)
	title.add_theme_color_override("font_color", Color(0.96, 0.95, 1.0, 1.0))
	header.add_child(title)

	var close_btn := Button.new()
	close_btn.name = "CloseSettingsButton"
	close_btn.text = "✕"
	close_btn.custom_minimum_size = Vector2(84, 84)
	close_btn.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	close_btn.focus_mode = Control.FOCUS_NONE
	close_btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	close_btn.add_theme_font_override("font", UIStyle.get_font_bold())
	close_btn.add_theme_font_size_override("font_size", 34)
	UIStyle.apply_button_states(
		close_btn,
		Color(0.16, 0.07, 0.26, 0.92),
		Color(0.88, 0.54, 0.78, 0.78),
		18,
		0,
		0,
		Color(0.98, 0.92, 0.97, 1.0)
	)
	close_btn.pressed.connect(close_settings)
	header.add_child(close_btn)

	_rebuild_pill_styles(pal)

	var scroll: ScrollContainer = SmoothScroll.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	root_vbox.add_child(scroll)

	var scroll_pad := MarginContainer.new()
	scroll_pad.mouse_filter = Control.MOUSE_FILTER_PASS
	scroll_pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll_pad.add_theme_constant_override("margin_right", 10)
	scroll.add_child(scroll_pad)

	var content := VBoxContainer.new()
	content.mouse_filter = Control.MOUSE_FILTER_PASS
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override("separation", 16)
	scroll_pad.add_child(content)

	# 1. Lo-Fi Theme Picker (2x2 GridContainer)
	var theme_card := _make_section_card("LO-FI COLOR PALETTE")
	content.add_child(theme_card)
	var theme_grid := GridContainer.new()
	theme_grid.name = "ThemeGrid"
	theme_grid.mouse_filter = Control.MOUSE_FILTER_PASS
	theme_grid.columns = 2
	theme_grid.add_theme_constant_override("h_separation", 12)
	theme_grid.add_theme_constant_override("v_separation", 12)
	theme_card.get_child(0).add_child(theme_grid)
	for i in range(THEME_NAMES.size()):
		var btn := _make_option_button("ThemeBtn%d" % i, THEME_NAMES[i], 80, UIStyle.FONT_BODY)
		var idx := i
		btn.pressed.connect(func() -> void: set_active_theme(idx, true))
		theme_grid.add_child(btn)
		_theme_buttons.append(btn)

	# 2. Synth Instrument Picker (3-col HBoxContainer)
	var synth_card := _make_section_card("HARMONIC SYNTH PACK")
	content.add_child(synth_card)
	var synth_row := HBoxContainer.new()
	synth_row.mouse_filter = Control.MOUSE_FILTER_PASS
	synth_row.add_theme_constant_override("separation", 10)
	synth_card.get_child(0).add_child(synth_row)
	for i in range(SYNTH_NAMES.size()):
		var btn := _make_option_button("SynthBtn%d" % i, SYNTH_NAMES[i], 80, UIStyle.FONT_CAPTION)
		btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		var idx := i
		btn.pressed.connect(func() -> void: set_active_synth(idx, true))
		synth_row.add_child(btn)
		_synth_buttons.append(btn)

	# 2b. Orb Skin Picker (2-column Grid for generous mobile touch targets)
	var skin_card := _make_section_card("ORB SKIN (EARNED COSMETICS)")
	content.add_child(skin_card)
	_orb_skin_grid = GridContainer.new()
	_orb_skin_grid.name = "OrbSkinGrid"
	_orb_skin_grid.mouse_filter = Control.MOUSE_FILTER_PASS
	_orb_skin_grid.columns = 2
	_orb_skin_grid.add_theme_constant_override("h_separation", 12)
	_orb_skin_grid.add_theme_constant_override("v_separation", 12)
	skin_card.get_child(0).add_child(_orb_skin_grid)

	# 2c. Harmonic Trail Style Picker (2-column Grid)
	var trail_card := _make_section_card("HARMONIC TRAIL STYLE")
	content.add_child(trail_card)
	_trail_style_grid = GridContainer.new()
	_trail_style_grid.name = "TrailStyleGrid"
	_trail_style_grid.mouse_filter = Control.MOUSE_FILTER_PASS
	_trail_style_grid.columns = 2
	_trail_style_grid.add_theme_constant_override("h_separation", 12)
	_trail_style_grid.add_theme_constant_override("v_separation", 12)
	trail_card.get_child(0).add_child(_trail_style_grid)

	# 3. Audio Volume, Mobile Haptics & Motion Comfort
	var audio_card := _make_section_card("AUDIO, HAPTICS & COMFORT")
	content.add_child(audio_card)
	var audio_vbox: VBoxContainer = audio_card.get_child(0)

	var vol_row := HBoxContainer.new()
	vol_row.mouse_filter = Control.MOUSE_FILTER_PASS
	vol_row.add_theme_constant_override("separation", 16)
	audio_vbox.add_child(vol_row)

	_vol_label = Label.new()
	_vol_label.text = "SFX VOLUME: 85%"
	_vol_label.custom_minimum_size = Vector2(250, 0)
	_vol_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_vol_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_vol_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_vol_label.add_theme_color_override("font_color", Color(0.88, 0.94, 1.0, 0.95))
	vol_row.add_child(_vol_label)

	_vol_slider = HSlider.new()
	_vol_slider.name = "VolumeSlider"
	_vol_slider.min_value = 0.0
	_vol_slider.max_value = 1.0
	_vol_slider.step = 0.05
	_vol_slider.value = _volume_linear
	_vol_slider.custom_minimum_size = Vector2(0, 64)
	_vol_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_vol_slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_vol_slider.value_changed.connect(_on_volume_slider_changed)
	vol_row.add_child(_vol_slider)

	_haptics_button = _make_option_button("HapticsToggleButton", "HAPTICS: ON (Perfects & Slams)", 80, UIStyle.FONT_BODY)
	_haptics_button.pressed.connect(_on_haptics_pressed)
	audio_vbox.add_child(_haptics_button)

	_ambient_button = _make_option_button("AmbientToggleButton", "AMBIENT PAD: ON (Lo-Fi Drone)", 80, UIStyle.FONT_BODY)
	_ambient_button.pressed.connect(_on_ambient_pressed)
	audio_vbox.add_child(_ambient_button)

	_reduced_motion_button = _make_option_button("ReducedMotionToggleButton", "REDUCED MOTION: OFF", 80, UIStyle.FONT_BODY)
	_reduced_motion_button.pressed.connect(_on_reduced_motion_pressed)
	audio_vbox.add_child(_reduced_motion_button)

	# 4. Lifetime Stats Card
	var stats_card := _make_section_card("LIFETIME JOURNEY STATS")
	content.add_child(stats_card)
	_stats_label = Label.new()
	_stats_label.name = "LifetimeStatsLabel"
	_stats_label.text = "Playtime: 0m"
	_stats_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_stats_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_stats_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_stats_label.add_theme_constant_override("line_spacing", 10)
	_stats_label.add_theme_color_override("font_color", Color(0.90, 0.86, 0.98, 0.94))
	stats_card.get_child(0).add_child(_stats_label)

	# 5. Save Backup (Export / Import Base64)
	var backup_card := _make_section_card("CLOUD-FREE SAVE BACKUP (BASE64)")
	content.add_child(backup_card)
	var backup_vbox: VBoxContainer = backup_card.get_child(0)

	_save_code_input = LineEdit.new()
	_save_code_input.name = "SaveCodeInput"
	_save_code_input.placeholder_text = "Export to copy save code, or paste backup code here..."
	_save_code_input.custom_minimum_size = Vector2(0, 74)
	_save_code_input.add_theme_font_override("font", UIStyle.get_font_regular())
	_save_code_input.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_save_code_input.add_theme_color_override("font_color", Color(0.94, 0.98, 1.0, 1.0))
	backup_vbox.add_child(_save_code_input)

	var backup_row := HBoxContainer.new()
	backup_row.mouse_filter = Control.MOUSE_FILTER_PASS
	backup_row.add_theme_constant_override("separation", 12)
	backup_vbox.add_child(backup_row)

	var export_btn := _make_option_button("ExportSaveButton", "EXPORT & COPY", 80, UIStyle.FONT_BODY)
	UIStyle.apply_button_states(
		export_btn,
		Color(0.09, 0.24, 0.34, 0.96),
		Color(0.50, 0.88, 0.94, 0.92),
		14,
		14,
		10,
		Color(0.95, 0.99, 1.0, 1.0)
	)
	export_btn.pressed.connect(func() -> void: save_export_requested.emit())
	backup_row.add_child(export_btn)

	var import_btn := _make_option_button("ImportSaveButton", "IMPORT CODE", 80, UIStyle.FONT_BODY)
	UIStyle.apply_button_states(
		import_btn,
		Color(0.26, 0.14, 0.30, 0.96),
		Color(0.96, 0.80, 0.52, 0.92),
		14,
		14,
		10,
		Color(0.99, 0.94, 0.80, 1.0)
	)
	import_btn.pressed.connect(func() -> void: save_import_requested.emit(_save_code_input.text.strip_edges()))
	backup_row.add_child(import_btn)

	_backup_status_label = Label.new()
	_backup_status_label.name = "BackupStatusLabel"
	_backup_status_label.text = ""
	_backup_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_backup_status_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_backup_status_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_backup_status_label.add_theme_color_override("font_color", Color(0.56, 0.94, 0.84, 0.95))
	backup_vbox.add_child(_backup_status_label)

	# 6. Cosmic Supporter Pack Card (Ethical one-time entitlement)
	var sup_card := _make_section_card("★ COSMIC SUPPORTER PACK")
	content.add_child(sup_card)
	var sup_vbox: VBoxContainer = sup_card.get_child(0)

	var sup_desc := Label.new()
	sup_desc.text = "One-time thank-you pack: +1 Permanent Lab Slot • 24h & Ad-Free 2× Offline Earnings • Instant access to all 6 Orb Skins & 4 Trail Styles."
	sup_desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sup_desc.add_theme_font_override("font", UIStyle.get_font_regular())
	sup_desc.add_theme_font_size_override("font_size", 23)
	sup_desc.add_theme_constant_override("line_spacing", 4)
	sup_desc.add_theme_color_override("font_color", Color(0.88, 0.86, 0.98, 0.92))
	sup_vbox.add_child(sup_desc)

	var sup_row := HBoxContainer.new()
	sup_row.mouse_filter = Control.MOUSE_FILTER_PASS
	sup_row.add_theme_constant_override("separation", 12)
	sup_vbox.add_child(sup_row)

	_supporter_button = _make_option_button("SupporterPackButton", "UNLOCK SUPPORTER PACK ★", 86, 25)
	_supporter_button.add_theme_font_override("font", UIStyle.get_font_bold())
	UIStyle.apply_button_states(
		_supporter_button,
		Color(0.28, 0.14, 0.32, 0.96),
		Color(0.96, 0.80, 0.52, 0.94),
		16,
		16,
		10,
		Color(0.99, 0.94, 0.80, 1.0),
		Color(0.09, 0.24, 0.34, 0.94),
		Color(0.50, 0.88, 0.94, 0.88),
		Color(0.92, 0.99, 0.98, 1.0)
	)
	_supporter_button.pressed.connect(func() -> void:
		if not _supporter_button.disabled:
			supporter_purchase_requested.emit()
	)
	sup_row.add_child(_supporter_button)

	_supporter_restore_button = _make_option_button("RestorePurchasesButton", "RESTORE", 86, 23)
	_supporter_restore_button.size_flags_horizontal = Control.SIZE_SHRINK_END
	_supporter_restore_button.custom_minimum_size = Vector2(188, 86)
	UIStyle.apply_button_states(
		_supporter_restore_button,
		Color(0.11, 0.06, 0.22, 0.88),
		Color(0.56, 0.38, 0.76, 0.56),
		16,
		14,
		10,
		Color(0.88, 0.92, 0.98, 0.94)
	)
	_supporter_restore_button.pressed.connect(func() -> void: supporter_restore_requested.emit())
	sup_row.add_child(_supporter_restore_button)

	_supporter_status_label = Label.new()
	_supporter_status_label.name = "SupporterStatusLabel"
	_supporter_status_label.text = ""
	_supporter_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_supporter_status_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_supporter_status_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_supporter_status_label.add_theme_color_override("font_color", Color(0.56, 0.96, 0.84, 0.95))
	sup_vbox.add_child(_supporter_status_label)

	_refresh_option_styles()


func _rebuild_pill_styles(pal: Dictionary) -> void:
	var p_bg: Color = pal["accent_primary_bg"]
	var p_bdr: Color = pal["accent_primary"]
	var d_bg: Color = pal["card_dim_bg"]
	var d_bdr: Color = pal["border_muted"]
	var g_bg: Color = pal["accent_gold_bg"]
	var g_bdr: Color = pal["accent_gold"]

	_pill_active_style = UIStyle.make_glass_style(p_bg, p_bdr, 14, 14, 10)
	_pill_active_hover = UIStyle.make_glass_style(p_bg.lightened(0.08), p_bdr.lightened(0.10), 14, 14, 10)
	_pill_active_pressed = UIStyle.make_glass_style(p_bg.darkened(0.08), p_bdr, 14, 14, 10)

	_pill_inactive_style = UIStyle.make_glass_style(d_bg, d_bdr, 14, 14, 10)
	_pill_inactive_hover = UIStyle.make_glass_style(d_bg.lightened(0.08), d_bdr.lightened(0.14), 14, 14, 10)
	_pill_inactive_pressed = UIStyle.make_glass_style(d_bg.darkened(0.08), d_bdr, 14, 14, 10)

	_pill_gold_style = UIStyle.make_glass_style(g_bg, g_bdr, 14, 14, 10)
	_pill_gold_hover = UIStyle.make_glass_style(g_bg.lightened(0.08), g_bdr.lightened(0.10), 14, 14, 10)
	_pill_gold_pressed = UIStyle.make_glass_style(g_bg.darkened(0.08), g_bdr, 14, 14, 10)

	_pill_locked_style = UIStyle.make_glass_style(
		Color(0.075, 0.038, 0.145, 0.74),
		Color(0.38, 0.25, 0.52, 0.38),
		14,
		12,
		10
	)


func apply_safe_insets(top_px: int, bottom_px: int, vp_width: float = 1080.0) -> void:
	_ensure_ui()
	if _modal_panel == null:
		return
	var half_w := minf(maxf(vp_width, 320.0) * 0.465, 504.0)
	_modal_panel.anchor_left = 0.5
	_modal_panel.anchor_right = 0.5
	_modal_panel.offset_left = -half_w
	_modal_panel.offset_right = half_w
	_modal_panel.offset_top = maxf(0.0, float(top_px) - 36.0)
	_modal_panel.offset_bottom = -maxf(0.0, float(bottom_px) - 32.0)


func apply_theme_palette(theme_id: int) -> void:
	_ensure_ui()
	var pal := UIStyle.get_palette(theme_id)
	if _modal_style != null:
		_modal_style.bg_color = pal["panel_bg"]
		_modal_style.border_color = pal["border"]
	for s in _section_styles:
		s.bg_color = pal["card_bg"]
		s.border_color = pal["border_muted"]
	_rebuild_pill_styles(pal)
	_refresh_option_styles()


func _make_section_card(heading: String) -> PanelContainer:
	var pal := UIStyle.get_palette(_active_theme)
	var panel := PanelContainer.new()
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var style := UIStyle.make_glass_style(pal["card_bg"], pal["border_muted"], 20, 22, 18)
	_section_styles.append(style)
	panel.add_theme_stylebox_override("panel", style)

	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	vbox.add_theme_constant_override("separation", 14)
	panel.add_child(vbox)

	var lbl := Label.new()
	lbl.text = heading
	lbl.add_theme_font_override("font", UIStyle.get_font_tracked())
	lbl.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	lbl.add_theme_color_override("font_color", Color(0.96, 0.82, 0.56, 0.95))
	vbox.add_child(lbl)
	return panel


func _make_option_button(
	node_name: String,
	label_text: String,
	min_h: int = 80,
	font_sz: int = UIStyle.FONT_BODY
) -> Button:
	var btn := Button.new()
	btn.name = node_name
	btn.text = label_text
	btn.mouse_filter = Control.MOUSE_FILTER_PASS
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn.custom_minimum_size = Vector2(0, min_h)
	btn.focus_mode = Control.FOCUS_NONE
	btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_override("font", UIStyle.get_font_semibold())
	btn.add_theme_font_size_override("font_size", font_sz)
	btn.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
	return btn


func _apply_toggle_pill(btn: Button, active: bool, use_gold: bool = false) -> void:
	if active:
		btn.add_theme_stylebox_override("normal", _pill_gold_style if use_gold else _pill_active_style)
		btn.add_theme_stylebox_override("hover", _pill_gold_hover if use_gold else _pill_active_hover)
		btn.add_theme_stylebox_override("pressed", _pill_gold_pressed if use_gold else _pill_active_pressed)
		var col := Color(0.99, 0.93, 0.76, 1.0) if use_gold else Color(0.95, 0.99, 1.0, 1.0)
		btn.add_theme_color_override("font_color", col)
		btn.add_theme_color_override("font_hover_color", col.lightened(0.05))
		btn.add_theme_color_override("font_pressed_color", col.darkened(0.05))
	else:
		btn.add_theme_stylebox_override("normal", _pill_inactive_style)
		btn.add_theme_stylebox_override("hover", _pill_inactive_hover)
		btn.add_theme_stylebox_override("pressed", _pill_inactive_pressed)
		btn.add_theme_color_override("font_color", Color(0.80, 0.75, 0.92, 0.88))
		btn.add_theme_color_override("font_hover_color", Color(0.92, 0.90, 0.98, 0.98))
		btn.add_theme_color_override("font_pressed_color", Color(0.76, 0.72, 0.88, 0.90))


func open_settings() -> void:
	_ensure_ui()
	_backup_status_label.text = ""
	_supporter_status_label.text = ""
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


func set_reduced_motion(enabled: bool, emit_sig: bool = false) -> void:
	_ensure_ui()
	_reduced_motion = enabled
	_refresh_option_styles()
	if emit_sig:
		reduced_motion_toggled.emit(_reduced_motion)


func is_reduced_motion() -> bool:
	return _reduced_motion


func set_export_code(code: String, status_msg: String) -> void:
	_ensure_ui()
	_save_code_input.text = code
	set_backup_status(status_msg, true)


func set_backup_status(status_msg: String, is_ok: bool) -> void:
	_ensure_ui()
	_backup_status_label.text = status_msg
	_backup_status_label.add_theme_color_override(
		"font_color",
		Color(0.56, 0.94, 0.82, 0.96) if is_ok else Color(0.96, 0.56, 0.64, 0.96)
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
		var btn := _make_option_button("OrbSkinBtn%d" % idx, "", 96, UIStyle.FONT_CAPTION)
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
			_apply_toggle_pill(btn, equipped, false)
		else:
			btn.text = "🔒 %s\n%s" % [String(s.get("name", "")), String(s.get("unlock_hint", ""))]
			btn.disabled = true
			btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
			btn.add_theme_stylebox_override("disabled", _pill_locked_style)
			btn.add_theme_color_override("font_disabled_color", Color(0.68, 0.62, 0.80, 0.82))

	while _trail_style_buttons.size() < trails.size():
		var idx := _trail_style_buttons.size()
		var btn := _make_option_button("TrailStyleBtn%d" % idx, "", 96, UIStyle.FONT_CAPTION)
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
			_apply_toggle_pill(btn, equipped, true)
		else:
			btn.text = "🔒 %s\n%s" % [String(t.get("name", "")), String(t.get("unlock_hint", ""))]
			btn.disabled = true
			btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
			btn.add_theme_stylebox_override("disabled", _pill_locked_style)
			btn.add_theme_color_override("font_disabled_color", Color(0.68, 0.62, 0.80, 0.82))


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
		_apply_toggle_pill(_theme_buttons[i], i == _active_theme, false)

	for i in range(_synth_buttons.size()):
		_apply_toggle_pill(_synth_buttons[i], i == _active_synth, true)

	_haptics_button.text = "HAPTICS: ON (Perfects & Slams)" if _haptics_enabled else "HAPTICS: OFF"
	_apply_toggle_pill(_haptics_button, _haptics_enabled, false)

	_ambient_button.text = "AMBIENT PAD: ON (Lo-Fi Drone)" if _ambient_enabled else "AMBIENT PAD: OFF"
	_apply_toggle_pill(_ambient_button, _ambient_enabled, false)

	_reduced_motion_button.text = "REDUCED MOTION: ON (Calm Static Sky)" if _reduced_motion else "REDUCED MOTION: OFF"
	_apply_toggle_pill(_reduced_motion_button, _reduced_motion, false)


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


func _on_reduced_motion_pressed() -> void:
	_reduced_motion = not _reduced_motion
	_refresh_option_styles()
	reduced_motion_toggled.emit(_reduced_motion)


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

extends Control

const SAVE_PATH := "user://skyclimb_save.json"
const PREFS_PATH := "user://skyclimb_prefs.json"
const AUTOSAVE_INTERVAL_SEC := 10.0
const MODAL_SYNC_INTERVAL_SEC := 0.2
const SettingsWindowScript := preload("res://scripts/settings_window.gd")
const StoreServicesScript := preload("res://scripts/store_services.gd")
const UIStyle := preload("res://scripts/ui_style.gd")

var _sim: Node
var _audio: HarmonicAudio
var _store_services: Node
var _arena: ArenaView
var _store_window: StoreWindow
var _settings_window: Control
var _safe_margin: MarginContainer
var _backdrop_mat: ShaderMaterial
var _hud_panel_style: StyleBoxFlat
var _hud_title_label: Label
var _zone_fill_style: StyleBoxFlat
var _zone_meta_row: HBoxContainer
var _store_badge_style: StyleBoxFlat

var _theme_id: int = 0
var _synth_id: int = 0
var _sfx_volume: float = 0.85
var _sfx_muted: bool = false
var _haptics_enabled: bool = true
var _ambient_enabled: bool = true
var _reduced_motion: bool = true

var _energy_label: Label
var _eps_label: Label
var _alt_label: Label
var _best_label: Label
var _zone_label: Label
var _zone_shards_divider: Label
var _shards_label: Label
var _combo_divider: Label
var _combo_label: Label
var _zone_progress_bar: ProgressBar
var _next_goal_label: Label
var _cosmic_event_label: Label
var _sound_button: Button
var _opts_button: Button
var _reset_button: Button

var _store_button: Button
var _store_btn_normal: StyleBoxFlat
var _store_btn_hover: StyleBoxFlat
var _store_btn_pressed: StyleBoxFlat
var _store_badge: PanelContainer
var _store_badge_label: Label

var _reset_overlay: Control
var _offline_overlay: Control
var _offline_desc_label: Label
var _offline_double_button: Button
var _victory_overlay: Control
var _victory_desc_label: Label
var _autosave_timer: float = 0.0
var _clock_tick_timer: float = 0.0
var _modal_sync_timer: float = 0.0
var _last_energy_text: String = ""
var _last_store_notifications: int = -1
var _biome_envelope_alt: float = 0.0
var _zone_mood: float = 0.0
var _zone_level_smooth: float = 0.0
var _biome_progress_smooth: float = 0.0


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	theme = UIStyle.build_app_theme(_theme_id)

	_init_simulation()
	_init_audio()
	_init_store_services()
	_build_ui()
	_apply_safe_area_insets()
	if get_viewport() != null:
		get_viewport().size_changed.connect(_apply_safe_area_insets)
	if DisplayServer.get_name() != "headless" and not OS.has_feature("mobile"):
		DisplayServer.window_set_min_size(Vector2i(320, 480))
	_load_prefs()
	_load_game()
	if _sim != null:
		var boot_done: Array = _sim.tick_clock(int(Time.get_unix_time_from_system()))
		if not boot_done.is_empty():
			_arena.add_research_completions(boot_done)
	_refresh_ui()
	if _sim != null:
		var init_hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(init_hud, 0.0, _sim.get_sky_rings())
		_sync_backdrop_uniforms(init_hud, 0.0)
	else:
		_sync_backdrop_uniforms({}, 0.0)


func get_sim() -> Node:
	return _sim


func get_store_window() -> StoreWindow:
	return _store_window


func get_settings_window() -> Control:
	return _settings_window


func get_store_services() -> Node:
	return _store_services


func get_audio() -> HarmonicAudio:
	return _audio


func _close_competing_overlays() -> void:
	if _reset_overlay != null:
		_reset_overlay.visible = false
	if _offline_overlay != null:
		_offline_overlay.visible = false
	if _victory_overlay != null:
		_victory_overlay.visible = false


func open_settings() -> void:
	if _settings_window == null:
		return
	close_store()
	_close_competing_overlays()
	if _sim != null:
		_settings_window.update_stats(_sim.get_hud_snapshot())
		_settings_window.update_cosmetics(_sim.get_orb_skins(), _sim.get_trail_styles())
	_settings_window.open_settings()


func close_settings() -> void:
	if _settings_window != null:
		_settings_window.close_settings()


func open_store() -> void:
	if _store_window == null:
		return
	close_settings()
	_close_competing_overlays()
	if _sim != null:
		_sync_store_window(_sim.get_hud_snapshot())
	_store_window.open_store()


func _sync_store_window(hud: Dictionary) -> void:
	if _store_window == null or _sim == null:
		return
	var bulk_mode := _store_window.get_bulk_mode()
	var now_ts := int(Time.get_unix_time_from_system())
	_store_window.update_store(
		hud,
		_sim.get_upgrades_for_bulk(bulk_mode),
		_sim.get_prestige_upgrades(),
		_sim.get_milestones(),
		_sim.get_research_projects(now_ts),
		_sim.get_void_relics(),
		_sim.get_challenges(),
		_sim.get_daily_status(now_ts),
		_sim.get_bounties(),
		_sim.get_constellations()
	)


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


func _init_store_services() -> void:
	_store_services = StoreServicesScript.new()
	_store_services.name = "StoreServices"
	add_child(_store_services)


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
	_safe_margin = MarginContainer.new()
	_safe_margin.name = "SafeMargin"
	_safe_margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_safe_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_safe_margin.add_theme_constant_override("margin_left", 32)
	_safe_margin.add_theme_constant_override("margin_right", 32)
	_safe_margin.add_theme_constant_override("margin_top", 36)
	_safe_margin.add_theme_constant_override("margin_bottom", 32)
	add_child(_safe_margin)

	var root_vbox := VBoxContainer.new()
	root_vbox.name = "MainLayout"
	root_vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root_vbox.add_theme_constant_override("separation", 14)
	_safe_margin.add_child(root_vbox)

	# 3. Compact Top Glass HUD Panel
	var hud_panel := _build_hud_panel()
	root_vbox.add_child(hud_panel)

	# 4. Full-Height SkyClimb Playfield (ArenaView)
	_arena = ArenaView.new()
	_arena.name = "ArenaView"
	_arena.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_arena.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_arena.playfield_tapped.connect(_on_playfield_tapped)
	_arena.comet_tapped.connect(_on_comet_tapped)
	root_vbox.add_child(_arena)

	# 5. Bottom Store Bar
	var store_bar := _build_store_bar()
	root_vbox.add_child(store_bar)

	# 6. Separate Frosted-Glass Store Window Overlay (hidden by default)
	_store_window = StoreWindow.new()
	_store_window.name = "StoreWindow"
	_store_window.upgrade_selected.connect(_on_upgrade_requested)
	_store_window.bulk_mode_changed.connect(_on_bulk_mode_changed)
	_store_window.auto_buyer_toggled.connect(_on_auto_buyer_toggled)
	_store_window.flight_core_selected.connect(_on_flight_core_selected)
	_store_window.research_requested.connect(_on_research_requested)
	_store_window.overdrive_requested.connect(_on_overdrive_requested)
	_store_window.daily_claim_requested.connect(_on_daily_claim_requested)
	_store_window.prestige_requested.connect(_on_prestige_requested)
	_store_window.prestige_upgrade_selected.connect(_on_prestige_upgrade_requested)
	_store_window.constellation_selected.connect(_on_constellation_selected)
	_store_window.cosmic_fold_requested.connect(_on_cosmic_fold_requested)
	_store_window.void_relic_selected.connect(_on_void_relic_selected)
	_store_window.challenge_start_requested.connect(_on_challenge_start_requested)
	_store_window.challenge_exit_requested.connect(_on_challenge_exit_requested)
	_store_window.astral_beacon_requested.connect(_on_astral_beacon_requested)
	_store_window.bounty_claim_requested.connect(_on_bounty_claim_requested)
	_store_window.tab_changed.connect(_on_store_view_changed)
	_store_window.filter_changed.connect(_on_store_filter_changed)
	add_child(_store_window)

	# 7. Reset Confirmation, Offline Earnings & Astral Beacon Victory Overlays (hidden initially)
	_reset_overlay = _build_reset_overlay()
	add_child(_reset_overlay)

	_offline_overlay = _build_offline_overlay()
	add_child(_offline_overlay)

	_victory_overlay = _build_victory_overlay()
	add_child(_victory_overlay)

	# 8. Settings & Lifetime Stats Modal (hidden initially)
	_settings_window = SettingsWindowScript.new()
	_settings_window.name = "SettingsWindow"
	_settings_window.theme_selected.connect(_on_theme_selected)
	_settings_window.synth_selected.connect(_on_synth_selected)
	_settings_window.volume_changed.connect(_on_volume_changed)
	_settings_window.haptics_toggled.connect(_on_haptics_toggled)
	_settings_window.ambient_toggled.connect(_on_ambient_toggled)
	_settings_window.reduced_motion_toggled.connect(_on_reduced_motion_toggled)
	_settings_window.orb_skin_selected.connect(_on_orb_skin_selected)
	_settings_window.trail_style_selected.connect(_on_trail_style_selected)
	_settings_window.supporter_purchase_requested.connect(_on_supporter_purchase_requested)
	_settings_window.supporter_restore_requested.connect(_on_supporter_restore_requested)
	_settings_window.save_export_requested.connect(_on_save_export_requested)
	_settings_window.save_import_requested.connect(_on_save_import_requested)
	add_child(_settings_window)


func _build_hud_panel() -> PanelContainer:
	var pal := UIStyle.get_palette(_theme_id)
	var panel := PanelContainer.new()
	panel.name = "HudPanel"
	_hud_panel_style = UIStyle.make_glass_style(
		pal["glass_bg"],
		pal["border"],
		24,
		24,
		16
	)
	panel.add_theme_stylebox_override("panel", _hud_panel_style)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 8)
	panel.add_child(vbox)

	# Header row
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 10)
	vbox.add_child(header)

	_hud_title_label = Label.new()
	_hud_title_label.text = "COSMIC PULSE"
	_hud_title_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hud_title_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_hud_title_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_hud_title_label.add_theme_font_override("font", UIStyle.get_font_tracked())
	_hud_title_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_hud_title_label.add_theme_color_override("font_color", Color(0.94, 0.76, 0.90, 0.94))
	header.add_child(_hud_title_label)

	_sound_button = _make_pill_button("SFX ON", Color(0.50, 0.86, 0.92, 0.66))
	_sound_button.pressed.connect(_on_sound_pressed)
	header.add_child(_sound_button)

	_opts_button = _make_pill_button("OPTS", Color(0.76, 0.64, 0.96, 0.68))
	_opts_button.pressed.connect(open_settings)
	header.add_child(_opts_button)

	_reset_button = _make_pill_button("RESET", Color(0.88, 0.52, 0.74, 0.66))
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
	_energy_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_energy_label.add_theme_font_size_override("font_size", UIStyle.FONT_HERO)
	_energy_label.add_theme_color_override("font_color", Color(0.95, 0.97, 0.99, 1.0))
	_energy_label.add_theme_color_override("font_shadow_color", Color(0.78, 0.42, 0.68, 0.34))
	_energy_label.add_theme_constant_override("shadow_offset_x", 0)
	_energy_label.add_theme_constant_override("shadow_offset_y", 3)
	energy_box.add_child(_energy_label)

	var energy_caption := Label.new()
	energy_caption.text = "ENERGY"
	energy_caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	energy_caption.add_theme_font_override("font", UIStyle.get_font_tracked())
	energy_caption.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	energy_caption.add_theme_color_override("font_color", Color(0.86, 0.76, 0.92, 0.80))
	energy_box.add_child(energy_caption)

	# Compact stats strip: EpsLabel • AltLabel • BestLabel
	var stats_row := HBoxContainer.new()
	stats_row.alignment = BoxContainer.ALIGNMENT_CENTER
	stats_row.add_theme_constant_override("separation", 18)
	vbox.add_child(stats_row)

	_eps_label = Label.new()
	_eps_label.name = "EpsLabel"
	_eps_label.text = "0.0/s"
	_eps_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_eps_label.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	_eps_label.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.96))
	stats_row.add_child(_eps_label)

	stats_row.add_child(_make_stat_divider())

	_alt_label = Label.new()
	_alt_label.name = "AltLabel"
	_alt_label.text = "ALT 0.0m"
	_alt_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_alt_label.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	_alt_label.add_theme_color_override("font_color", Color(0.94, 0.74, 0.88, 0.96))
	stats_row.add_child(_alt_label)

	stats_row.add_child(_make_stat_divider())

	_best_label = Label.new()
	_best_label.name = "BestLabel"
	_best_label.text = "BEST 0.0m"
	_best_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_best_label.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	_best_label.add_theme_color_override("font_color", Color(0.97, 0.82, 0.50, 0.98))
	stats_row.add_child(_best_label)

	# Row A: Zone name & multiplier (left-aligned with ellipsis, zero horizontal overflow)
	_zone_label = Label.new()
	_zone_label.name = "ZoneLabel"
	_zone_label.text = "NEON GRID • 1.0x  (Next: 50m)"
	_zone_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	_zone_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_zone_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_zone_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_zone_label.add_theme_font_size_override("font_size", 23)
	_zone_label.add_theme_color_override("font_color", Color(0.86, 0.80, 0.96, 0.94))
	vbox.add_child(_zone_label)

	# Row B: Centered Shards / Prisms / Streak (auto-hides cleanly when empty)
	_zone_meta_row = HBoxContainer.new()
	_zone_meta_row.name = "ZoneShardsRow"
	_zone_meta_row.alignment = BoxContainer.ALIGNMENT_CENTER
	_zone_meta_row.add_theme_constant_override("separation", 14)
	_zone_meta_row.visible = false
	vbox.add_child(_zone_meta_row)

	_zone_shards_divider = _make_stat_divider()
	_zone_shards_divider.visible = false
	_zone_meta_row.add_child(_zone_shards_divider)

	_shards_label = Label.new()
	_shards_label.name = "ShardsLabel"
	_shards_label.text = "★ 0 SHARDS"
	_shards_label.visible = false
	_shards_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_shards_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_shards_label.add_theme_color_override("font_color", Color(0.96, 0.80, 0.52, 0.98))
	_zone_meta_row.add_child(_shards_label)

	_combo_divider = _make_stat_divider()
	_combo_divider.visible = false
	_zone_meta_row.add_child(_combo_divider)

	_combo_label = Label.new()
	_combo_label.name = "ComboLabel"
	_combo_label.text = "COMBO 1.0x"
	_combo_label.visible = false
	_combo_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_combo_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_combo_label.add_theme_color_override("font_color", Color(0.56, 0.90, 0.95, 0.96))
	_zone_meta_row.add_child(_combo_label)

	# Sleek 8px pastel next-zone progress bar
	_zone_progress_bar = ProgressBar.new()
	_zone_progress_bar.name = "ZoneProgressBar"
	_zone_progress_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_zone_progress_bar.custom_minimum_size = Vector2(0, 8)
	_zone_progress_bar.show_percentage = false
	_zone_progress_bar.min_value = 0.0
	_zone_progress_bar.max_value = 1.0
	var zp_bg := StyleBoxFlat.new()
	zp_bg.bg_color = Color(0.14, 0.075, 0.24, 0.86)
	zp_bg.set_corner_radius_all(4)
	_zone_fill_style = StyleBoxFlat.new()
	_zone_fill_style.bg_color = pal["accent_primary"]
	_zone_fill_style.set_corner_radius_all(4)
	_zone_progress_bar.add_theme_stylebox_override("background", zp_bg)
	_zone_progress_bar.add_theme_stylebox_override("fill", _zone_fill_style)
	vbox.add_child(_zone_progress_bar)

	# Stacked Next-Cliff breadcrumb & active 2h Cosmic Event / Overdrive indicator (zero squeeze!)
	var goal_col := VBoxContainer.new()
	goal_col.name = "GoalEventRow"
	goal_col.add_theme_constant_override("separation", 4)
	vbox.add_child(goal_col)

	_next_goal_label = Label.new()
	_next_goal_label.name = "NextGoalLabel"
	_next_goal_label.text = "NEXT CLIFF: Vapor Trampoline (200 ⚡)"
	_next_goal_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_next_goal_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_next_goal_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_next_goal_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_next_goal_label.add_theme_color_override("font_color", Color(0.80, 0.86, 0.96, 0.88))
	goal_col.add_child(_next_goal_label)

	_cosmic_event_label = Label.new()
	_cosmic_event_label.name = "CosmicEventLabel"
	_cosmic_event_label.text = "SOLAR WIND • +35%"
	_cosmic_event_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_cosmic_event_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_cosmic_event_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_cosmic_event_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_cosmic_event_label.add_theme_color_override("font_color", Color(0.96, 0.82, 0.56, 0.94))
	goal_col.add_child(_cosmic_event_label)

	return panel


func _build_store_bar() -> CenterContainer:
	var pal := UIStyle.get_palette(_theme_id)
	var bar := CenterContainer.new()
	bar.name = "StoreBar"
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE

	_store_button = Button.new()
	_store_button.name = "StoreButton"
	_store_button.custom_minimum_size = Vector2(480, 106)
	_store_button.focus_mode = Control.FOCUS_NONE
	_store_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_store_button.pressed.connect(open_store)

	var base_bg: Color = pal["panel_bg"]
	var base_bdr: Color = pal["accent_secondary"]
	var hover_bdr: Color = pal["accent_primary"]
	_store_btn_normal = UIStyle.make_glass_style(base_bg, Color(base_bdr.r, base_bdr.g, base_bdr.b, 0.72), 53, 32, 14)
	_store_btn_hover = UIStyle.make_glass_style(base_bg.lightened(0.08), Color(hover_bdr.r, hover_bdr.g, hover_bdr.b, 0.90), 53, 32, 14)
	_store_btn_pressed = UIStyle.make_glass_style(base_bg.darkened(0.08), Color(base_bdr.r, base_bdr.g, base_bdr.b, 0.90), 53, 32, 14)
	_store_button.add_theme_stylebox_override("normal", _store_btn_normal)
	_store_button.add_theme_stylebox_override("hover", _store_btn_hover)
	_store_button.add_theme_stylebox_override("pressed", _store_btn_pressed)
	_store_button.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
	bar.add_child(_store_button)

	var content_center := CenterContainer.new()
	content_center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	content_center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_store_button.add_child(content_center)

	var hbox := HBoxContainer.new()
	hbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	hbox.alignment = BoxContainer.ALIGNMENT_CENTER
	hbox.add_theme_constant_override("separation", 16)
	content_center.add_child(hbox)

	var store_lbl := Label.new()
	store_lbl.text = "STORE"
	store_lbl.mouse_filter = Control.MOUSE_FILTER_IGNORE
	store_lbl.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	store_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_H1)
	store_lbl.add_theme_color_override("font_color", Color(0.95, 0.98, 1.0, 1.0))
	hbox.add_child(store_lbl)

	_store_badge = PanelContainer.new()
	_store_badge.name = "StoreBadge"
	_store_badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_store_badge.custom_minimum_size = Vector2(44, 44)
	_store_badge.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_store_badge.visible = false
	_store_badge_style = UIStyle.make_glass_style(
		pal["badge_bg"],
		pal["badge_border"],
		22,
		14,
		4
	)
	_store_badge.add_theme_stylebox_override("panel", _store_badge_style)
	hbox.add_child(_store_badge)

	_store_badge_label = Label.new()
	_store_badge_label.name = "StoreBadgeLabel"
	_store_badge_label.text = "0"
	_store_badge_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_store_badge_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_store_badge_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_store_badge_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_store_badge_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_store_badge_label.add_theme_color_override("font_color", Color(1.0, 0.98, 0.99, 1.0))
	_store_badge.add_child(_store_badge_label)

	return bar


func _build_reset_overlay() -> Control:
	var overlay := ColorRect.new()
	overlay.name = "ResetOverlay"
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.color = Color(0.035, 0.015, 0.095, 0.80)
	overlay.mouse_filter = Control.MOUSE_FILTER_STOP
	overlay.visible = false

	var center := CenterContainer.new()
	center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.add_child(center)

	var modal := PanelContainer.new()
	modal.custom_minimum_size = Vector2(880, 0)
	modal.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.09, 0.045, 0.18, 0.96),
		Color(0.88, 0.52, 0.74, 0.74),
		26,
		36,
		32
	))
	center.add_child(modal)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 22)
	modal.add_child(vbox)

	var title := Label.new()
	title.text = "Reset Cosmic Pulse?"
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	title.add_theme_font_override("font", UIStyle.get_font_bold())
	title.add_theme_font_size_override("font_size", UIStyle.FONT_H1)
	title.add_theme_color_override("font_color", Color(0.96, 0.96, 1.0, 1.0))
	vbox.add_child(title)

	var desc := Label.new()
	desc.text = "All Energy, Best Altitude, Sky Zones, Starlight Shards, Trampoline, Rockets, and Upgrades will return to initial state."
	desc.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	desc.add_theme_font_override("font", UIStyle.get_font_regular())
	desc.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	desc.add_theme_constant_override("line_spacing", 6)
	desc.add_theme_color_override("font_color", Color(0.86, 0.78, 0.96, 0.90))
	vbox.add_child(desc)

	var btn_row := HBoxContainer.new()
	btn_row.alignment = BoxContainer.ALIGNMENT_CENTER
	btn_row.add_theme_constant_override("separation", 24)
	vbox.add_child(btn_row)

	var cancel_btn := _make_modal_button("Cancel", Color(0.11, 0.16, 0.28, 0.94), Color(0.52, 0.86, 0.92, 0.78))
	cancel_btn.pressed.connect(_on_reset_cancelled)
	btn_row.add_child(cancel_btn)

	var confirm_btn := _make_modal_button("Reset", Color(0.36, 0.12, 0.30, 0.95), Color(0.90, 0.52, 0.74, 0.88))
	confirm_btn.pressed.connect(_on_reset_confirmed)
	btn_row.add_child(confirm_btn)

	return overlay


func _build_offline_overlay() -> Control:
	var overlay := ColorRect.new()
	overlay.name = "OfflineOverlay"
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.color = Color(0.035, 0.015, 0.095, 0.80)
	overlay.mouse_filter = Control.MOUSE_FILTER_STOP
	overlay.visible = false

	var center := CenterContainer.new()
	center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.add_child(center)

	var modal := PanelContainer.new()
	modal.custom_minimum_size = Vector2(880, 0)
	modal.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.085, 0.05, 0.185, 0.96),
		Color(0.52, 0.88, 0.94, 0.78),
		26,
		36,
		32
	))
	center.add_child(modal)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 22)
	modal.add_child(vbox)

	var title := Label.new()
	title.text = "WELCOME BACK"
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", UIStyle.FONT_H1)
	title.add_theme_color_override("font_color", Color(0.97, 0.86, 0.62, 1.0))
	vbox.add_child(title)

	_offline_desc_label = Label.new()
	_offline_desc_label.name = "OfflineDescLabel"
	_offline_desc_label.text = ""
	_offline_desc_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_offline_desc_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_offline_desc_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_offline_desc_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_offline_desc_label.add_theme_constant_override("line_spacing", 6)
	_offline_desc_label.add_theme_color_override("font_color", Color(0.90, 0.95, 1.0, 0.95))
	vbox.add_child(_offline_desc_label)

	var btn_row := HBoxContainer.new()
	btn_row.alignment = BoxContainer.ALIGNMENT_CENTER
	btn_row.add_theme_constant_override("separation", 22)
	vbox.add_child(btn_row)

	var collect_btn := _make_modal_button("Collect ⚡", Color(0.09, 0.24, 0.34, 0.95), Color(0.52, 0.88, 0.94, 0.92))
	collect_btn.pressed.connect(func() -> void: _offline_overlay.visible = false)
	btn_row.add_child(collect_btn)

	_offline_double_button = _make_modal_button("2× Overdrive ⚡", Color(0.32, 0.13, 0.34, 0.95), Color(0.96, 0.80, 0.52, 0.94))
	_offline_double_button.pressed.connect(_on_offline_double_pressed)
	btn_row.add_child(_offline_double_button)

	return overlay


func _build_victory_overlay() -> Control:
	var overlay := ColorRect.new()
	overlay.name = "VictoryOverlay"
	overlay.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.color = Color(0.035, 0.015, 0.095, 0.84)
	overlay.mouse_filter = Control.MOUSE_FILTER_STOP
	overlay.visible = false

	var center := CenterContainer.new()
	center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	overlay.add_child(center)

	var modal := PanelContainer.new()
	modal.custom_minimum_size = Vector2(900, 0)
	modal.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.095, 0.055, 0.215, 0.96),
		Color(0.96, 0.82, 0.54, 0.88),
		26,
		38,
		34
	))
	center.add_child(modal)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 22)
	modal.add_child(vbox)

	var title := Label.new()
	title.text = "★ ASTRAL BEACON LIT ★"
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", UIStyle.FONT_H1)
	title.add_theme_color_override("font_color", Color(0.98, 0.88, 0.60, 1.0))
	vbox.add_child(title)

	_victory_desc_label = Label.new()
	_victory_desc_label.name = "VictoryDescLabel"
	_victory_desc_label.text = ""
	_victory_desc_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_victory_desc_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_victory_desc_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_victory_desc_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_victory_desc_label.add_theme_constant_override("line_spacing", 6)
	_victory_desc_label.add_theme_color_override("font_color", Color(0.91, 0.95, 1.0, 0.96))
	vbox.add_child(_victory_desc_label)

	var btn_row := HBoxContainer.new()
	btn_row.alignment = BoxContainer.ALIGNMENT_CENTER
	vbox.add_child(btn_row)

	var cont_btn := _make_modal_button("Endless Ascent ★", Color(0.24, 0.13, 0.42, 0.96), Color(0.96, 0.82, 0.54, 0.94))
	cont_btn.custom_minimum_size = Vector2(360, 88)
	cont_btn.pressed.connect(func() -> void: _victory_overlay.visible = false)
	btn_row.add_child(cont_btn)

	return overlay


func _make_stat_divider() -> Label:
	var lbl := Label.new()
	lbl.text = "•"
	lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
	lbl.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	lbl.add_theme_color_override("font_color", Color(0.82, 0.56, 0.86, 0.66))
	return lbl


func _make_pill_button(label_text: String, border_col: Color) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.custom_minimum_size = Vector2(0, 68)
	btn.focus_mode = Control.FOCUS_NONE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_override("font", UIStyle.get_font_semibold())
	btn.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	UIStyle.apply_button_states(
		btn,
		Color(0.11, 0.055, 0.21, 0.86),
		border_col,
		16,
		18,
		10,
		Color(0.92, 0.96, 1.0, 0.96)
	)
	return btn


func _make_modal_button(label_text: String, bg: Color, border: Color) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.custom_minimum_size = Vector2(280, 88)
	btn.focus_mode = Control.FOCUS_NONE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_override("font", UIStyle.get_font_semibold())
	btn.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	UIStyle.apply_button_states(btn, bg, border, 18, 28, 14, Color(0.97, 0.98, 1.0, 1.0))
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
			var meteor_mult := float(landing.get("meteor_multiplier", 1.0))
			var norm_pos := 0.35 if used_tramp else 0.15
			var speed_ratio := clampf(speed / 22.0, 0.4, 1.7)
			_audio.play_bounce(norm_pos, speed_ratio)
			if meteor_mult >= 1.45:
				_audio.play_meteor_slam(clampf((meteor_mult - 1.0) / 1.5, 0.3, 1.0))
				_vibrate(28)

	var rings: Array = step_result.get("rings", [])
	if not rings.is_empty():
		_arena.add_ring_collects(rings)
		for ring in rings:
			_audio.play_ring_collect(int(ring.get("ring_index", 0)))

	var updrafts: Array = step_result.get("updrafts", [])
	if not updrafts.is_empty():
		_arena.add_updrafts(updrafts)
		var last_u: Dictionary = updrafts[updrafts.size() - 1]
		_audio.play_updraft_swell(int(last_u.get("band_index", 0)))

	var auto_comets: Array = step_result.get("auto_collected_comets", [])
	if not auto_comets.is_empty():
		for ac in auto_comets:
			_arena.add_comet_collect(ac)
		_audio.play_comet_chime()

	if bool(step_result.get("stage_three_ignited", false)):
		_audio.play_prestige_chord()
	elif bool(step_result.get("stage_two_ignited", false)):
		_audio.play_rocket_ignite(true)
	elif bool(step_result.get("rocket_ignited", false)):
		_audio.play_rocket_ignite(false)

	var auto_pulses: Array = step_result.get("auto_pulses", [])
	if not auto_pulses.is_empty():
		for ap in auto_pulses:
			_arena.add_pulse(ap)
			if bool(ap.get("succeeded", false)):
				_audio.play_tap()

	var triggered_pulses: Array = step_result.get("triggered_pulses", [])
	if not triggered_pulses.is_empty():
		for tp in triggered_pulses:
			_arena.add_pulse(tp)
			if bool(tp.get("succeeded", false)):
				if bool(tp.get("is_perfect", false)):
					_audio.play_perfect_bounce()
					_vibrate(22)
				else:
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
		var last_z: Dictionary = zone_unlocks[zone_unlocks.size() - 1]
		_audio.play_zone_discovery(int(last_z.get("zone_index", 0)))

	var milestones: Array = step_result.get("milestones", [])
	if not milestones.is_empty():
		_arena.add_milestone_unlocks(milestones)
		_audio.play_upgrade()

	var challenges_completed: Array = step_result.get("challenges_completed", [])
	if not challenges_completed.is_empty():
		_arena.add_challenge_completions(challenges_completed)
		_audio.play_prestige_chord()
		_save_game()

	var bounties_ready: Array = step_result.get("bounties_ready", [])
	if not bounties_ready.is_empty():
		_arena.add_bounties_ready(bounties_ready)
		_audio.play_upgrade()

	_clock_tick_timer += dt
	if _clock_tick_timer >= 1.0:
		_clock_tick_timer = 0.0
		var completed_res: Array = _sim.tick_clock(int(Time.get_unix_time_from_system()))
		if not completed_res.is_empty():
			_arena.add_research_completions(completed_res)
			_audio.play_prestige_chord()
			_save_game()

	var hud: Dictionary = _sim.get_hud_snapshot()
	_arena.update_state(hud, dt, _sim.get_sky_rings())
	_sync_backdrop_uniforms(hud, dt)

	_modal_sync_timer += dt
	var sync_modals := false
	if _modal_sync_timer >= MODAL_SYNC_INTERVAL_SEC:
		_modal_sync_timer = 0.0
		sync_modals = true
	_refresh_ui(hud, sync_modals)

	_autosave_timer += dt
	if _autosave_timer >= AUTOSAVE_INTERVAL_SEC:
		_autosave_timer = 0.0
		_save_game()


func _sync_backdrop_uniforms(hud: Dictionary = {}, dt: float = 0.0) -> void:
	if _backdrop_mat == null:
		return
	# Strictly monotonic per-run biome backdrop: advances smoothly ONCE as the run reaches higher
	# skies and NEVER falls back down during individual bounce descents!
	var run_env := maxf(float(hud.get("run_best_altitude", 0.0)), maxf(float(hud.get("altitude", 0.0)), 0.0))
	_biome_envelope_alt = maxf(_biome_envelope_alt, run_env)

	var alt_mood := clampf(log(1.0 + _biome_envelope_alt / 25.0) / log(1.0 + 1000000.0 / 25.0), 0.0, 1.0)
	var zone_idx := float(int(hud.get("zone_index", 0)))
	var zone_floor := clampf(zone_idx / 8.0, 0.0, 1.0) * 0.35
	var target_mood := clampf(maxf(alt_mood, zone_floor), 0.0, 1.0)

	var biome_alt := maxf(_biome_envelope_alt - 60.0, 0.0)
	var target_biome := clampf(log(1.0 + biome_alt / 140.0) / log(1.0 + 10000000.0 / 140.0), 0.0, 1.0)

	if dt <= 0.0:
		_zone_mood = target_mood
		_zone_level_smooth = zone_idx
		_biome_progress_smooth = target_biome
	else:
		var glacial := 1.0 - exp(-0.35 * dt)
		_zone_mood = lerpf(_zone_mood, target_mood, glacial)
		_zone_level_smooth = lerpf(_zone_level_smooth, zone_idx, glacial)
		_biome_progress_smooth = lerpf(_biome_progress_smooth, target_biome, glacial)
	_backdrop_mat.set_shader_parameter("altitude_norm", _zone_mood)
	_backdrop_mat.set_shader_parameter("zone_level", _zone_level_smooth)
	_backdrop_mat.set_shader_parameter("biome_progress", _biome_progress_smooth)
	_backdrop_mat.set_shader_parameter("ground_screens", 0.0)
	_backdrop_mat.set_shader_parameter("parallax_scroll", 0.0)
	_backdrop_mat.set_shader_parameter("reduced_motion", 1.0 if _reduced_motion else 0.0)
	_backdrop_mat.set_shader_parameter("theme_id", _theme_id)
	if _audio != null:
		_audio.set_altitude_mood(_zone_mood)


func _refresh_ui(hud: Dictionary = {}, sync_modals_now: bool = true) -> void:
	if _sim == null:
		return

	if hud.is_empty():
		hud = _sim.get_hud_snapshot()

	# Live counters refresh on the 5 Hz modal-sync cadence (or immediately after an action)
	# so digits never flicker every frame (anti-headache).
	if sync_modals_now:
		var energy_text := String(hud.get("energy_formatted", "0"))
		if energy_text != _last_energy_text:
			_last_energy_text = energy_text
			_energy_label.text = energy_text
		_eps_label.text = String(hud.get("eps_formatted", "0.0/s"))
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
	var prisms := int(hud.get("void_prisms", 0))
	var fold_count := int(hud.get("cosmic_fold_count", 0))
	var show_shards := shards > 0 or prestige_count > 0 or prisms > 0 or fold_count > 0
	_shards_label.visible = show_shards
	_zone_shards_divider.visible = false
	if show_shards:
		var shard_txt := "★ %s" % String(hud.get("starlight_shards_formatted", "0"))
		if prisms > 0 or fold_count > 0:
			_shards_label.text = "%s  •  ◈ %s" % [shard_txt, String(hud.get("void_prisms_formatted", "0"))]
		else:
			_shards_label.text = "%s SHARDS" % shard_txt

	var streak := int(hud.get("bounce_streak", 0))
	var show_combo := streak >= 2
	_combo_label.visible = show_combo
	_combo_divider.visible = show_shards and show_combo
	if _zone_meta_row != null:
		_zone_meta_row.visible = show_shards or show_combo
	if show_combo:
		var combo_mult := float(hud.get("combo_multiplier", 1.0))
		_combo_label.text = "STREAK %d • %.2fx" % [streak, combo_mult]

	_zone_progress_bar.value = clampf(float(hud.get("zone_progress_frac", 0.0)), 0.0, 1.0)
	_next_goal_label.text = String(hud.get("next_goal_text", ""))
	var ev_name := String(hud.get("cosmic_event_name", "Solar Wind")).to_upper()
	var ev_eff := String(hud.get("cosmic_event_effect", "+35% Thrust"))
	var surge_on := bool(hud.get("harmonic_surge_active", false))
	var od_on := bool(hud.get("overdrive_active", false))
	if surge_on or od_on:
		var parts: PackedStringArray = PackedStringArray()
		if surge_on:
			var s_fmt := String(hud.get("harmonic_surge_formatted", "")).replace(" ", "")
			parts.append("★2× %s" % s_fmt)
		if od_on:
			var od_fmt := String(hud.get("overdrive_formatted", "")).replace(" ", "")
			parts.append("⚡+50%% %s" % od_fmt)
		parts.append(ev_name)
		_cosmic_event_label.text = " • ".join(parts)
		_cosmic_event_label.add_theme_color_override(
			"font_color",
			Color(0.56, 0.96, 0.96, 0.98) if surge_on else Color(0.98, 0.86, 0.52, 0.98)
		)
	else:
		_cosmic_event_label.text = "%s • %s" % [ev_name, ev_eff]
		_cosmic_event_label.add_theme_color_override("font_color", Color(0.84, 0.78, 0.98, 0.88))

	var notifications := int(hud.get("total_store_notifications", 0))
	if notifications != _last_store_notifications:
		_last_store_notifications = notifications
		_store_badge.visible = notifications > 0
		_store_badge_label.text = str(notifications)
		_refresh_store_button_tint()

	if sync_modals_now:
		if _store_window != null and _store_window.is_open():
			_sync_store_window(hud)
		if _settings_window != null and _settings_window.is_open():
			_settings_window.update_stats(hud)
			_settings_window.update_cosmetics(_sim.get_orb_skins(), _sim.get_trail_styles())


func _on_playfield_tapped() -> void:
	if _sim == null:
		return
	var pulse: Dictionary = _sim.tap()
	_arena.add_pulse(pulse)
	if bool(pulse.get("succeeded", false)):
		if bool(pulse.get("is_perfect", false)):
			_audio.play_perfect_bounce()
			_vibrate(22)
		elif float(pulse.get("energy_gained", 0.0)) > 0.0:
			_audio.play_tap()
	_refresh_ui()


func _on_comet_tapped() -> void:
	if _sim == null:
		return
	var res: Dictionary = _sim.collect_comet()
	if bool(res.get("collected", false)):
		_arena.add_comet_collect(res)
		_audio.play_comet_chime()
		_vibrate(16)
		var now_ts := int(Time.get_unix_time_from_system())
		var completed_res: Array = _sim.tick_clock(now_ts)
		if not completed_res.is_empty():
			_arena.add_research_completions(completed_res)
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_daily_claim_requested() -> void:
	if _sim == null:
		return
	var now_ts := int(Time.get_unix_time_from_system())
	var rep: Dictionary = _sim.claim_daily_reward(now_ts)
	if bool(rep.get("claimed", false)):
		_audio.play_prestige_chord()
		_vibrate(18)
		_arena.add_daily_claim_toast(String(rep.get("summary", "Daily Resonance Claimed!")))
		var hud: Dictionary = _sim.get_hud_snapshot()
		_refresh_ui(hud)
		_save_game()


func _apply_safe_area_insets() -> void:
	if _safe_margin == null:
		return
	var left := 32
	var right := 32
	var top := 36
	var bottom := 32
	var vp := get_viewport()
	var vp_size := vp.get_visible_rect().size if vp != null else Vector2(1080.0, 1920.0)
	if vp_size.x <= 0.0 or vp_size.y <= 0.0:
		vp_size = Vector2(1080.0, 1920.0)

	# Only apply DisplayServer.get_display_safe_area() on mobile fullscreen cutouts.
	# On desktop, get_display_safe_area() returns the entire monitor work area in screen
	# coordinates (including docks/top bars/multi-monitor offsets), which breaks layout on resize.
	if DisplayServer.get_name() != "headless" and OS.has_feature("mobile"):
		var win_size := Vector2(DisplayServer.window_get_size())
		var safe := DisplayServer.get_display_safe_area()
		if win_size.x > 0.0 and win_size.y > 0.0 and safe.size.x > 0 and safe.size.y > 0:
			var scale_x := vp_size.x / win_size.x
			var scale_y := vp_size.y / win_size.y
			var inset_l := clampi(int(round(float(safe.position.x) * scale_x)), 0, 180)
			var inset_t := clampi(int(round(float(safe.position.y) * scale_y)), 0, 180)
			var inset_r := clampi(int(round(maxf(0.0, win_size.x - float(safe.end.x)) * scale_x)), 0, 180)
			var inset_b := clampi(int(round(maxf(0.0, win_size.y - float(safe.end.y)) * scale_y)), 0, 180)
			left = maxi(28, inset_l + 16)
			right = maxi(28, inset_r + 16)
			top = maxi(34, inset_t + 16)
			bottom = maxi(28, inset_b + 16)

	# On wide/desktop/maximized/tablet viewports, keep the playable portrait column centered
	# at max 1080px while the cosmic shader backdrop seamlessly fills the full window.
	var max_content_w := 1080.0
	if vp_size.x > max_content_w:
		var side_extra := int(floor((vp_size.x - max_content_w) * 0.5))
		left += side_extra
		right += side_extra

	_safe_margin.add_theme_constant_override("margin_left", left)
	_safe_margin.add_theme_constant_override("margin_right", right)
	_safe_margin.add_theme_constant_override("margin_top", top)
	_safe_margin.add_theme_constant_override("margin_bottom", bottom)
	if _backdrop_mat != null:
		_backdrop_mat.set_shader_parameter("viewport_aspect", clampf(vp_size.x / vp_size.y, 0.25, 4.0))
	if _arena != null:
		_arena.queue_redraw()
	if _store_window != null:
		_store_window.apply_safe_insets(top, bottom, vp_size.x)
	if _settings_window != null:
		_settings_window.apply_safe_insets(top, bottom, vp_size.x)


func _on_upgrade_requested(upgrade_key: String, bulk_mode: int = 1) -> void:
	if _sim == null:
		return
	var bought: int = _sim.buy_upgrade_bulk(upgrade_key, bulk_mode)
	if bought > 0:
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_bulk_mode_changed(_bulk_mode: int) -> void:
	if _sim != null and _store_window != null and _store_window.is_open():
		_sync_store_window(_sim.get_hud_snapshot())


func _on_store_view_changed(_tab_name: String) -> void:
	if _sim != null and _store_window != null and _store_window.is_open():
		_sync_store_window(_sim.get_hud_snapshot())


func _on_store_filter_changed() -> void:
	if _sim != null and _store_window != null and _store_window.is_open():
		_sync_store_window(_sim.get_hud_snapshot())


func _on_auto_buyer_toggled(enabled: bool) -> void:
	if _sim == null:
		return
	_sim.set_auto_buyer_enabled(enabled)
	_refresh_ui()
	_save_game()


func _on_flight_core_selected(core_key: String) -> void:
	if _sim == null:
		return
	if _sim.set_flight_core(core_key):
		_audio.play_tap()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_research_requested(key: String) -> void:
	if _sim == null:
		return
	var now_ts := int(Time.get_unix_time_from_system())
	if _sim.start_research(key, now_ts):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_refresh_ui(hud)
		_save_game()


func _on_overdrive_requested() -> void:
	if _sim == null:
		return
	var apply_od := func(ok: bool) -> void:
		if not ok or _sim == null:
			return
		_sim.activate_overdrive(7200.0)
		_audio.play_prestige_chord()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_refresh_ui(hud)
		_save_game()
	if _store_services != null:
		_store_services.request_rewarded_ad("overdrive_2h", apply_od)
	else:
		apply_od.call(true)


func _on_offline_double_pressed() -> void:
	_offline_overlay.visible = false
	if _sim == null:
		return
	var apply_double := func(ok: bool) -> void:
		if not ok or _sim == null:
			return
		var bonus: float = _sim.claim_offline_double_bonus()
		if bonus > 0.0:
			_audio.play_upgrade()
			_refresh_ui()
			_save_game()
	if _store_services != null:
		_store_services.request_rewarded_ad("offline_double", apply_double)
	else:
		apply_double.call(true)


func _on_bounty_claim_requested(slot: int) -> void:
	if _sim == null:
		return
	var rep: Dictionary = _sim.claim_bounty(slot)
	if bool(rep.get("claimed", false)):
		_audio.play_comet_chime()
		_vibrate(18)
		_arena.add_daily_claim_toast(String(rep.get("summary", "Bounty Claimed!")))
		var now_ts := int(Time.get_unix_time_from_system())
		var completed_res: Array = _sim.tick_clock(now_ts)
		if not completed_res.is_empty():
			_arena.add_research_completions(completed_res)
		var hud: Dictionary = _sim.get_hud_snapshot()
		_refresh_ui(hud)
		_save_game()


func _on_orb_skin_selected(skin_key: String) -> void:
	if _sim == null:
		return
	if _sim.equip_orb_skin(skin_key):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_trail_style_selected(style_key: String) -> void:
	if _sim == null:
		return
	if _sim.equip_trail_style(style_key):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_supporter_purchase_requested() -> void:
	if _sim == null:
		return
	var on_done := func(success: bool) -> void:
		if not success or _sim == null:
			if _settings_window != null:
				var already_owned := bool(_sim.get_hud_snapshot().get("supporter_pack_owned", false)) if _sim != null else false
				_settings_window.update_supporter_status(already_owned, "Purchase cancelled.")
			return
		_sim.set_supporter_pack_owned(true)
		_audio.play_prestige_chord()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_refresh_ui(hud)
		if _settings_window != null:
			_settings_window.update_supporter_status(true, "★ Cosmic Supporter Pack activated! Thank you!")
			_settings_window.update_cosmetics(_sim.get_orb_skins(), _sim.get_trail_styles())
		_save_game()
	if _store_services != null:
		_store_services.purchase_supporter_pack(on_done)
	else:
		on_done.call(true)


func _on_supporter_restore_requested() -> void:
	if _sim == null:
		return
	var on_restored := func(owned: bool) -> void:
		if _sim == null:
			return
		if owned:
			_sim.set_supporter_pack_owned(true)
			_audio.play_prestige_chord()
			_refresh_ui()
			if _settings_window != null:
				_settings_window.update_supporter_status(true, "★ Supporter Pack restored!")
				_settings_window.update_cosmetics(_sim.get_orb_skins(), _sim.get_trail_styles())
			_save_game()
		else:
			var already := bool(_sim.get_hud_snapshot().get("supporter_pack_owned", false))
			if _settings_window != null:
				_settings_window.update_supporter_status(already, "★ Supporter Pack already active." if already else "No previous store purchase found on this device.")
	if _store_services != null:
		_store_services.restore_purchases(on_restored)
	else:
		on_restored.call(false)


func _on_prestige_requested() -> void:
	if _sim == null:
		return
	var earned: int = _sim.trigger_prestige()
	if earned > 0:
		_audio.play_prestige_chord()
		_arena.clear_effects()
		_biome_envelope_alt = 0.0
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_sync_backdrop_uniforms(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _on_prestige_upgrade_requested(key: String) -> void:
	if _sim == null:
		return
	if _sim.buy_prestige_upgrade(key):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_constellation_selected(key: String) -> void:
	if _sim == null:
		return
	if _sim.buy_constellation(key):
		_audio.play_prestige_chord()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_cosmic_fold_requested() -> void:
	if _sim == null:
		return
	var prisms: int = _sim.trigger_cosmic_fold()
	if prisms > 0:
		_audio.play_prestige_chord()
		_arena.clear_effects()
		_biome_envelope_alt = 0.0
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_sync_backdrop_uniforms(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _on_void_relic_selected(key: String) -> void:
	if _sim == null:
		return
	if _sim.buy_void_relic(key):
		_audio.play_upgrade()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_refresh_ui(hud)
		_save_game()


func _on_challenge_start_requested(key: String) -> void:
	if _sim == null:
		return
	if _sim.start_challenge(key):
		_audio.play_upgrade()
		_arena.clear_effects()
		_biome_envelope_alt = 0.0
		close_store()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_sync_backdrop_uniforms(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _on_challenge_exit_requested() -> void:
	if _sim == null:
		return
	_sim.exit_challenge()
	_audio.play_tap()
	_biome_envelope_alt = 0.0
	var hud: Dictionary = _sim.get_hud_snapshot()
	_arena.update_state(hud, 0.0, _sim.get_sky_rings())
	_sync_backdrop_uniforms(hud, 0.0)
	_refresh_ui(hud)
	_save_game()


func _on_astral_beacon_requested() -> void:
	if _sim == null:
		return
	if _sim.build_astral_beacon_stage():
		_audio.play_prestige_chord()
		var hud: Dictionary = _sim.get_hud_snapshot()
		_refresh_ui(hud)
		_save_game()
		if bool(hud.get("astral_beacon_complete", false)) and _victory_overlay != null:
			var secs := int(float(hud.get("total_playtime_secs", 0.0)))
			var hrs := int(secs / 3600)
			var mins := int((secs % 3600) / 60)
			_victory_desc_label.text = (
				"You illuminated the Astral Beacon across Infinite Vapor!\n\n"
				+ "Best Altitude: %s\n"
				+ "Lifetime Energy: %s ⚡\n"
				+ "Playtime: %dh %dm  •  Cosmic Folds: %d\n\n"
				+ "Enjoy +250%% permanent Energy in Endless Ascent."
			) % [
				String(hud.get("best_altitude_formatted", "10.00Gm")),
				String(hud.get("total_energy_formatted", "0")),
				hrs,
				mins,
				int(hud.get("cosmic_fold_count", 0))
			]
			close_store()
			_victory_overlay.visible = true


func _on_sound_pressed() -> void:
	_sfx_muted = not _audio.is_muted()
	_audio.set_muted(_sfx_muted)
	_sound_button.text = "MUTED" if _sfx_muted else "SFX ON"
	_save_prefs()


func _vibrate(duration_ms: int) -> void:
	if not _haptics_enabled:
		return
	if DisplayServer.get_name() == "headless":
		return
	Input.vibrate_handheld(duration_ms)


func _refresh_store_button_tint() -> void:
	if _store_btn_normal == null:
		return
	var pal := UIStyle.get_palette(_theme_id)
	var acc_p: Color = pal["accent_primary"]
	var acc_s: Color = pal["accent_secondary"]
	if _last_store_notifications > 0:
		var p_bg: Color = pal["accent_primary_bg"]
		_store_btn_normal.bg_color = p_bg
		_store_btn_normal.border_color = Color(acc_p.r, acc_p.g, acc_p.b, 0.88)
	else:
		_store_btn_normal.bg_color = pal["panel_bg"]
		_store_btn_normal.border_color = Color(acc_s.r, acc_s.g, acc_s.b, 0.68)


func _apply_theme_palette() -> void:
	theme = UIStyle.build_app_theme(_theme_id)
	var pal := UIStyle.get_palette(_theme_id)
	if _hud_panel_style != null:
		_hud_panel_style.bg_color = pal["glass_bg"]
		_hud_panel_style.border_color = pal["border"]
	if _hud_title_label != null:
		var sec: Color = pal["accent_secondary"]
		_hud_title_label.add_theme_color_override("font_color", Color(sec.r, sec.g, sec.b, 0.96))
	if _zone_fill_style != null:
		_zone_fill_style.bg_color = pal["accent_primary"]
	if _store_btn_hover != null and _store_btn_pressed != null:
		var base_bg: Color = pal["panel_bg"]
		var acc_p: Color = pal["accent_primary"]
		var acc_s: Color = pal["accent_secondary"]
		_store_btn_hover.bg_color = base_bg.lightened(0.08)
		_store_btn_hover.border_color = Color(acc_p.r, acc_p.g, acc_p.b, 0.92)
		_store_btn_pressed.bg_color = base_bg.darkened(0.08)
		_store_btn_pressed.border_color = Color(acc_s.r, acc_s.g, acc_s.b, 0.90)
	if _store_badge_style != null:
		_store_badge_style.bg_color = pal["badge_bg"]
		_store_badge_style.border_color = pal["badge_border"]
	_refresh_store_button_tint()
	if _store_window != null:
		_store_window.apply_theme_palette(_theme_id)
	if _settings_window != null:
		_settings_window.apply_theme_palette(_theme_id)


func _on_theme_selected(theme_id: int) -> void:
	_theme_id = clampi(theme_id, 0, 3)
	if _backdrop_mat != null:
		_backdrop_mat.set_shader_parameter("theme_id", _theme_id)
	_apply_theme_palette()
	_audio.play_tap()
	_save_prefs()


func _on_synth_selected(synth_id: int) -> void:
	_synth_id = clampi(synth_id, 0, 2)
	_audio.set_instrument(_synth_id)
	_audio.play_upgrade()
	_save_prefs()


func _on_volume_changed(vol_linear: float) -> void:
	_sfx_volume = clampf(vol_linear, 0.0, 1.0)
	_audio.set_volume_linear(_sfx_volume)
	_save_prefs()


func _on_haptics_toggled(enabled: bool) -> void:
	_haptics_enabled = enabled
	if _haptics_enabled:
		_vibrate(18)
	_save_prefs()


func _on_ambient_toggled(enabled: bool) -> void:
	_ambient_enabled = enabled
	if _audio != null:
		_audio.set_ambient_enabled(_ambient_enabled)
	_save_prefs()


func _on_reduced_motion_toggled(enabled: bool) -> void:
	_reduced_motion = enabled
	if _arena != null:
		_arena.set_reduced_motion(_reduced_motion)
	if _backdrop_mat != null:
		_backdrop_mat.set_shader_parameter("reduced_motion", 1.0 if _reduced_motion else 0.0)
	_save_prefs()


func _on_save_export_requested() -> void:
	if _sim == null or _settings_window == null:
		return
	var now_ts := int(Time.get_unix_time_from_system())
	var json_str: String = _sim.save_json_at(now_ts)
	if json_str.is_empty():
		_settings_window.set_backup_status("Export failed: empty state.", false)
		return
	var b64 := Marshalls.utf8_to_base64(json_str)
	if DisplayServer.get_name() != "headless":
		DisplayServer.clipboard_set(b64)
	_settings_window.set_export_code(b64, "Save code exported & copied to clipboard!")


func _on_save_import_requested(code: String) -> void:
	if _sim == null or _settings_window == null:
		return
	var clean_code := code.replace(" ", "").replace("\n", "").replace("\r", "").replace("\t", "")
	if clean_code.is_empty():
		_settings_window.set_backup_status("Paste a Base64 save code first.", false)
		return
	var decoded := Marshalls.base64_to_utf8(clean_code)
	if decoded.is_empty() or not _sim.load_json(decoded):
		_settings_window.set_backup_status("Invalid save code — current progress kept.", false)
		return
	_audio.play_prestige_chord()
	_arena.clear_effects()
	_biome_envelope_alt = 0.0
	var now_ts := int(Time.get_unix_time_from_system())
	var completed_res: Array = _sim.tick_clock(now_ts)
	if not completed_res.is_empty():
		_arena.add_research_completions(completed_res)
	var hud: Dictionary = _sim.get_hud_snapshot()
	_arena.update_state(hud, 0.0, _sim.get_sky_rings())
	_sync_backdrop_uniforms(hud, 0.0)
	_refresh_ui(hud)
	_save_game()
	_settings_window.set_backup_status("Save imported successfully!", true)


func _save_prefs() -> void:
	var data := {
		"theme_id": _theme_id,
		"synth_id": _synth_id,
		"sfx_volume": _sfx_volume,
		"sfx_muted": _sfx_muted,
		"haptics_enabled": _haptics_enabled,
		"ambient_enabled": _ambient_enabled,
		"reduced_motion": _reduced_motion,
		"comfort_v2": true,
	}
	var file := FileAccess.open(PREFS_PATH, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(data))
		file.flush()


func _load_prefs() -> void:
	if FileAccess.file_exists(PREFS_PATH):
		var file := FileAccess.open(PREFS_PATH, FileAccess.READ)
		if file != null:
			var parsed: Variant = JSON.parse_string(file.get_as_text())
			if parsed is Dictionary:
				var d: Dictionary = parsed
				_theme_id = clampi(int(d.get("theme_id", 0)), 0, 3)
				_synth_id = clampi(int(d.get("synth_id", 0)), 0, 2)
				_sfx_volume = clampf(float(d.get("sfx_volume", 0.85)), 0.0, 1.0)
				_sfx_muted = bool(d.get("sfx_muted", false))
				_haptics_enabled = bool(d.get("haptics_enabled", true))
				_ambient_enabled = bool(d.get("ambient_enabled", true))
				# Comfort v2 migration: older saves defaulted to OFF, so enable Reduced Motion once.
				if bool(d.get("comfort_v2", false)):
					_reduced_motion = bool(d.get("reduced_motion", true))
				else:
					_reduced_motion = true
	_audio.set_instrument(_synth_id)
	_audio.set_volume_linear(_sfx_volume)
	_audio.set_muted(_sfx_muted)
	_audio.set_ambient_enabled(_ambient_enabled)
	if _sound_button != null:
		_sound_button.text = "MUTED" if _sfx_muted else "SFX ON"
	if _arena != null:
		_arena.set_reduced_motion(_reduced_motion)
	if _backdrop_mat != null:
		_backdrop_mat.set_shader_parameter("theme_id", _theme_id)
		_backdrop_mat.set_shader_parameter("reduced_motion", 1.0 if _reduced_motion else 0.0)
	_apply_theme_palette()
	if _settings_window != null:
		_settings_window.set_active_theme(_theme_id, false)
		_settings_window.set_active_synth(_synth_id, false)
		_settings_window.set_volume_linear(_sfx_volume)
		_settings_window.set_haptics_enabled(_haptics_enabled)
		_settings_window.set_ambient_enabled(_ambient_enabled)
		_settings_window.set_reduced_motion(_reduced_motion, false)
	_save_prefs()


func _on_reset_pressed() -> void:
	close_store()
	close_settings()
	_reset_overlay.visible = true


func _on_reset_cancelled() -> void:
	_reset_overlay.visible = false


func _on_reset_confirmed() -> void:
	_reset_overlay.visible = false
	if _sim != null:
		_sim.reset_sim()
		_sim.tick_clock(int(Time.get_unix_time_from_system()))
		_arena.clear_effects()
		_biome_envelope_alt = 0.0
		var hud: Dictionary = _sim.get_hud_snapshot()
		_arena.update_state(hud, 0.0, _sim.get_sky_rings())
		_sync_backdrop_uniforms(hud, 0.0)
		_refresh_ui(hud)
		_save_game()


func _save_game() -> void:
	if _sim == null:
		return
	var now_ts := int(Time.get_unix_time_from_system())
	var json_str: String = _sim.save_json_at(now_ts)
	if json_str.is_empty():
		return
	var file := FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	if file != null:
		file.store_string(json_str)
		file.flush()


func _load_game() -> void:
	if _sim == null:
		return
	_biome_envelope_alt = 0.0
	if not FileAccess.file_exists(SAVE_PATH):
		return
	var file := FileAccess.open(SAVE_PATH, FileAccess.READ)
	if file != null:
		var content := file.get_as_text()
		_sim.load_or_default_json(content)
		var now_ts := int(Time.get_unix_time_from_system())
		var completed_res: Array = _sim.tick_clock(now_ts)
		if not completed_res.is_empty() and _arena != null:
			_arena.add_research_completions(completed_res)
		var report: Dictionary = _sim.claim_offline_earnings(now_ts)
		var gained := float(report.get("energy_gained", 0.0))
		var elapsed := int(report.get("elapsed_secs", 0))
		if gained > 0.0:
			_save_game()
		if gained > 0.0 and elapsed > 0 and _offline_overlay != null:
			var mins := int(elapsed / 60)
			var hrs := int(mins / 60)
			var rem_mins := mins % 60
			var dur_txt := ("%dh %dm" % [hrs, rem_mins]) if hrs > 0 else ("%dm %ds" % [mins, elapsed % 60])
			var e_fmt := String(report.get("energy_formatted", "0"))
			var is_supporter := bool(_sim.get_hud_snapshot().get("supporter_pack_owned", false))
			if _offline_double_button != null:
				_offline_double_button.visible = not is_supporter
			var bonus_note := "\n★ Ad-Free 2× Supporter Bonus Applied!" if is_supporter else ""
			_offline_desc_label.text = "While you were away (%s), your automated climb harvested:\n\n+%s ⚡ ENERGY%s" % [dur_txt, e_fmt, bonus_note]
			_offline_overlay.visible = true


func _unhandled_input(event: InputEvent) -> void:
	if not event.is_action_pressed("ui_cancel"):
		return
	if _reset_overlay != null and _reset_overlay.visible:
		_reset_overlay.visible = false
		get_viewport().set_input_as_handled()
	elif _offline_overlay != null and _offline_overlay.visible:
		_offline_overlay.visible = false
		get_viewport().set_input_as_handled()
	elif _victory_overlay != null and _victory_overlay.visible:
		_victory_overlay.visible = false
		get_viewport().set_input_as_handled()


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST or what == NOTIFICATION_APPLICATION_PAUSED or what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		_save_game()
	elif what == NOTIFICATION_APPLICATION_RESUMED and _sim != null:
		var completed_res: Array = _sim.tick_clock(int(Time.get_unix_time_from_system()))
		if not completed_res.is_empty() and _arena != null:
			_arena.add_research_completions(completed_res)
			if _audio != null:
				_audio.play_prestige_chord()
			_save_game()
		_refresh_ui()

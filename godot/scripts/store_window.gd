class_name StoreWindow
extends Control

signal upgrade_selected(key: String, bulk_mode: int)
signal bulk_mode_changed(bulk_mode: int)
signal auto_buyer_toggled(enabled: bool)
signal flight_core_selected(core_key: String)
signal research_requested(key: String)
signal overdrive_requested()
signal daily_claim_requested()
signal prestige_requested()
signal prestige_upgrade_selected(key: String)
signal constellation_selected(key: String)
signal cosmic_fold_requested()
signal void_relic_selected(key: String)
signal challenge_start_requested(key: String)
signal challenge_exit_requested()
signal astral_beacon_requested()
signal bounty_claim_requested(slot: int)
signal tab_changed(tab_name: String)
signal filter_changed()
signal closed()

const UIStyle := preload("res://scripts/ui_style.gd")
const SmoothScroll := preload("res://scripts/smooth_scroll_container.gd")
const UPGRADE_FILTER_KEYS := ["all", "affordable", "flight", "rockets", "idle"]
const FILTER_FLIGHT_KEYS := ["tap_thrust", "pulse_charge", "trampoline", "kinetic_capacitor"]
const FILTER_ROCKETS_KEYS := ["booster_rocket", "stage_two_booster", "stage_three_warp"]
const FILTER_IDLE_KEYS := ["impact_value", "auto_pulse", "orbital_drones"]

var _ui_built: bool = false
var _theme_id: int = 0
var _active_tab: String = "upgrades"
var _upgrades_highlight: bool = false
var _lab_highlight: bool = false
var _prestige_highlight: bool = false
var _goals_highlight: bool = false
var _bulk_mode: int = 1 # 1 = x1, 10 = x10, 0 = MAX
var _upgrade_filter: String = "all"
var _lab_filter: String = "all"
var _goals_filter: String = "all"
var _last_affordable_count: int = 0
var _auto_buyer_owned: bool = false
var _auto_buyer_enabled: bool = false
var _active_core_key: String = "pulse"

var _backdrop: ColorRect
var _modal_panel: PanelContainer
var _modal_style: StyleBoxFlat
var _energy_pill_style: StyleBoxFlat
var _energy_pill_label: Label
var _close_button: Button

var _upgrades_tab_button: Button
var _lab_tab_button: Button
var _prestige_tab_button: Button
var _milestones_tab_button: Button
var _tab_upgrades_active: StyleBoxFlat
var _tab_upgrades_hover: StyleBoxFlat
var _tab_upgrades_pressed: StyleBoxFlat
var _tab_upgrades_alert: StyleBoxFlat
var _tab_lab_active: StyleBoxFlat
var _tab_lab_hover: StyleBoxFlat
var _tab_lab_pressed: StyleBoxFlat
var _tab_lab_alert: StyleBoxFlat
var _tab_prestige_active: StyleBoxFlat
var _tab_prestige_hover: StyleBoxFlat
var _tab_prestige_pressed: StyleBoxFlat
var _tab_prestige_alert: StyleBoxFlat
var _tab_milestones_active: StyleBoxFlat
var _tab_milestones_hover: StyleBoxFlat
var _tab_milestones_pressed: StyleBoxFlat
var _tab_goals_alert: StyleBoxFlat
var _tab_inactive: StyleBoxFlat

var _upgrades_section: VBoxContainer
var _bulk_btn_1: Button
var _bulk_btn_10: Button
var _bulk_btn_max: Button
var _auto_buyer_button: Button
var _filter_buttons: Dictionary = {}
var _core_btn_pulse: Button
var _core_btn_harvester: Button
var _core_btn_slam: Button
var _core_summary_label: Label
var _pill_active_style: StyleBoxFlat
var _pill_active_hover: StyleBoxFlat
var _pill_active_pressed: StyleBoxFlat
var _pill_inactive_style: StyleBoxFlat
var _pill_inactive_hover: StyleBoxFlat
var _pill_inactive_pressed: StyleBoxFlat
var _pill_auto_on_style: StyleBoxFlat
var _pill_auto_on_hover: StyleBoxFlat
var _pill_auto_on_pressed: StyleBoxFlat
var _pill_core_active_style: StyleBoxFlat
var _pill_core_active_hover: StyleBoxFlat
var _pill_core_active_pressed: StyleBoxFlat
var _filter_active_style: StyleBoxFlat
var _filter_active_hover: StyleBoxFlat
var _filter_active_pressed: StyleBoxFlat
var _filter_inactive_style: StyleBoxFlat
var _filter_inactive_hover: StyleBoxFlat
var _filter_inactive_pressed: StyleBoxFlat
var _upgrades_pane: ScrollContainer
var _card_list: VBoxContainer
var _upgrades_empty_label: Label
var _cards: Array[UpgradeCard] = []
var _last_upgrades_meta: Array[Dictionary] = []

var _prestige_pane: ScrollContainer
var _prestige_vbox: VBoxContainer
var _prestige_card_list: VBoxContainer
var _shards_pill_label: Label
var _prestige_status_label: Label
var _prestige_button: Button
var _prestige_cards: Array[UpgradeCard] = []

var _constellations_summary_label: Label
var _constellations_list: VBoxContainer
var _constellation_rows: Array[Dictionary] = []

var _prisms_pill_label: Label
var _cosmic_fold_status_label: Label
var _cosmic_fold_button: Button
var _void_relic_list: VBoxContainer
var _void_relic_cards: Array[UpgradeCard] = []

var _lab_pane: ScrollContainer
var _lab_vbox: VBoxContainer
var _daily_title_label: Label
var _daily_mastery_label: Label
var _daily_preview_label: Label
var _daily_claim_button: Button
var _daily_pip_styles: Array[StyleBoxFlat] = []
var _daily_pip_labels: Array[Label] = []
var _lab_summary_label: Label
var _lab_filter_all_btn: Button
var _lab_filter_act_btn: Button
var _lab_empty_label: Label
var _overdrive_button: Button
var _research_rows: Array[Dictionary] = []

var _milestones_pane: ScrollContainer
var _milestones_vbox: VBoxContainer
var _goals_filter_all_btn: Button
var _goals_filter_act_btn: Button
var _bounties_summary_label: Label
var _bounties_list: VBoxContainer
var _bounty_rows: Array[Dictionary] = []
var _beacon_stage_label: Label
var _beacon_desc_label: Label
var _beacon_progress_bar: ProgressBar
var _beacon_button: Button
var _challenges_summary_label: Label
var _challenges_list: VBoxContainer
var _challenge_rows: Array[Dictionary] = []
var _milestone_summary_label: Label
var _milestones_list: VBoxContainer
var _milestone_rows: Array[Dictionary] = []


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

	var pal := UIStyle.get_palette(_theme_id)

	# Semi-transparent dark backdrop; clicking outside modal closes the store
	_backdrop = ColorRect.new()
	_backdrop.name = "StoreBackdrop"
	_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_backdrop.color = Color(0.035, 0.015, 0.095, 0.80)
	_backdrop.mouse_filter = Control.MOUSE_FILTER_STOP
	_backdrop.gui_input.connect(_on_backdrop_gui_input)
	add_child(_backdrop)

	# Wide mobile-friendly frosted-glass modal
	_modal_panel = PanelContainer.new()
	_modal_panel.name = "StoreModalPanel"
	_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_modal_panel.anchor_left = 0.035
	_modal_panel.anchor_right = 0.965
	_modal_panel.anchor_top = 0.045
	_modal_panel.anchor_bottom = 0.955
	_modal_panel.offset_left = 0.0
	_modal_panel.offset_right = 0.0
	_modal_panel.offset_top = 0.0
	_modal_panel.offset_bottom = 0.0
	_modal_panel.custom_minimum_size = Vector2(460, 560)

	_modal_style = UIStyle.make_glass_style(
		pal["panel_bg"],
		pal["border"],
		28,
		24,
		22
	)
	_modal_style.shadow_color = Color(0.02, 0.0, 0.08, 0.62)
	_modal_style.shadow_size = 24
	_modal_panel.add_theme_stylebox_override("panel", _modal_style)
	add_child(_modal_panel)

	var root_vbox := VBoxContainer.new()
	root_vbox.add_theme_constant_override("separation", 14)
	_modal_panel.add_child(root_vbox)

	# Header bar: Title + Live Energy pill + Close button
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 12)
	root_vbox.add_child(header)

	var title := Label.new()
	title.text = "COSMIC STORE"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", 34)
	title.add_theme_color_override("font_color", Color(0.97, 0.94, 1.0, 1.0))
	title.add_theme_color_override("font_shadow_color", Color(0.76, 0.40, 0.66, 0.36))
	title.add_theme_constant_override("shadow_offset_y", 2)
	header.add_child(title)

	var energy_pill := PanelContainer.new()
	energy_pill.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_energy_pill_style = UIStyle.make_glass_style(
		pal["accent_primary_bg"],
		pal["accent_primary"],
		16,
		18,
		10
	)
	energy_pill.add_theme_stylebox_override("panel", _energy_pill_style)
	header.add_child(energy_pill)

	_energy_pill_label = Label.new()
	_energy_pill_label.name = "StoreEnergyLabel"
	_energy_pill_label.text = "0 ⚡"
	_energy_pill_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_energy_pill_label.add_theme_font_size_override("font_size", 27)
	_energy_pill_label.add_theme_color_override("font_color", Color(0.56, 0.90, 0.95, 1.0))
	energy_pill.add_child(_energy_pill_label)

	_close_button = Button.new()
	_close_button.name = "CloseStoreButton"
	_close_button.text = "✕"
	_close_button.custom_minimum_size = Vector2(84, 84)
	_close_button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_close_button.focus_mode = Control.FOCUS_NONE
	_close_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_close_button.add_theme_font_override("font", UIStyle.get_font_bold())
	_close_button.add_theme_font_size_override("font_size", 34)
	UIStyle.apply_button_states(
		_close_button,
		Color(0.16, 0.07, 0.26, 0.92),
		Color(0.88, 0.54, 0.78, 0.78),
		18,
		0,
		0,
		Color(0.98, 0.92, 0.97, 1.0)
	)
	_close_button.pressed.connect(close_store)
	header.add_child(_close_button)

	# 4-tab bar: UPGRADES | LAB | PRESTIGE | GOALS
	var tab_bar := HBoxContainer.new()
	tab_bar.name = "StoreTabBar"
	tab_bar.add_theme_constant_override("separation", 8)
	root_vbox.add_child(tab_bar)

	_build_tab_and_pill_styles(pal)

	_upgrades_tab_button = _make_tab_button("UpgradesTabButton", "UPGRADES")
	_upgrades_tab_button.pressed.connect(func() -> void: set_tab("upgrades"))
	tab_bar.add_child(_upgrades_tab_button)

	_lab_tab_button = _make_tab_button("LabTabButton", "LAB")
	_lab_tab_button.pressed.connect(func() -> void: set_tab("lab"))
	tab_bar.add_child(_lab_tab_button)

	_prestige_tab_button = _make_tab_button("PrestigeTabButton", "PRESTIGE")
	_prestige_tab_button.pressed.connect(func() -> void: set_tab("prestige"))
	tab_bar.add_child(_prestige_tab_button)

	_milestones_tab_button = _make_tab_button("MilestonesTabButton", "GOALS")
	_milestones_tab_button.pressed.connect(func() -> void: set_tab("milestones"))
	tab_bar.add_child(_milestones_tab_button)

	# Soft pastel aqua-to-rose divider rule
	var div_grad := Gradient.new()
	div_grad.set_color(0, Color(0.50, 0.86, 0.92, 0.62))
	div_grad.set_color(1, Color(0.88, 0.52, 0.76, 0.62))
	var div_tex := GradientTexture2D.new()
	div_tex.gradient = div_grad
	div_tex.width = 256
	div_tex.height = 2
	div_tex.fill_from = Vector2(0.0, 0.5)
	div_tex.fill_to = Vector2(1.0, 0.5)
	var divider := TextureRect.new()
	divider.custom_minimum_size = Vector2(0, 2)
	divider.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	divider.texture = div_tex
	divider.mouse_filter = Control.MOUSE_FILTER_IGNORE
	root_vbox.add_child(divider)

	# UPGRADES section: Bulk-Buy Bar + Flight Core Loadout + Filter Bar + Scrollable Cards
	_upgrades_section = VBoxContainer.new()
	_upgrades_section.name = "UpgradesSection"
	_upgrades_section.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_upgrades_section.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_upgrades_section.add_theme_constant_override("separation", 12)
	root_vbox.add_child(_upgrades_section)

	var bulk_row := HBoxContainer.new()
	bulk_row.name = "BulkBuyBar"
	bulk_row.add_theme_constant_override("separation", 10)
	_upgrades_section.add_child(bulk_row)

	var buy_lbl := Label.new()
	buy_lbl.text = "BUY:"
	buy_lbl.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	buy_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
	buy_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	buy_lbl.add_theme_color_override("font_color", Color(0.84, 0.80, 0.94, 0.90))
	bulk_row.add_child(buy_lbl)

	_bulk_btn_1 = _make_small_pill("BulkX1Button", "×1", 68, 23, 88)
	_bulk_btn_1.pressed.connect(func() -> void: set_bulk_mode(1))
	bulk_row.add_child(_bulk_btn_1)

	_bulk_btn_10 = _make_small_pill("BulkX10Button", "×10", 68, 23, 96)
	_bulk_btn_10.pressed.connect(func() -> void: set_bulk_mode(10))
	bulk_row.add_child(_bulk_btn_10)

	_bulk_btn_max = _make_small_pill("BulkMaxButton", "MAX", 68, 23, 102)
	_bulk_btn_max.pressed.connect(func() -> void: set_bulk_mode(0))
	bulk_row.add_child(_bulk_btn_max)

	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bulk_row.add_child(spacer)

	_auto_buyer_button = _make_small_pill("AutoBuyerToggle", "AUTO-BUY: OFF", 68, 23, 190)
	_auto_buyer_button.visible = false
	_auto_buyer_button.pressed.connect(_on_auto_buyer_pressed)
	bulk_row.add_child(_auto_buyer_button)

	# Visually framed Flight Core Loadout box (distinct from Store Filters)
	var core_frame := PanelContainer.new()
	core_frame.name = "FlightCoreFrame"
	core_frame.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	core_frame.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.115, 0.06, 0.225, 0.82),
		Color(0.78, 0.52, 0.84, 0.48),
		16,
		16,
		12
	))
	_upgrades_section.add_child(core_frame)

	var core_box := VBoxContainer.new()
	core_box.name = "FlightCoreBar"
	core_box.add_theme_constant_override("separation", 8)
	core_frame.add_child(core_box)

	var core_header := Label.new()
	core_header.text = "FLIGHT CORE LOADOUT"
	core_header.add_theme_font_override("font", UIStyle.get_font_tracked())
	core_header.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	core_header.add_theme_color_override("font_color", Color(0.92, 0.78, 0.96, 0.90))
	core_box.add_child(core_header)

	var core_row := HBoxContainer.new()
	core_row.add_theme_constant_override("separation", 10)
	core_box.add_child(core_row)

	_core_btn_pulse = _make_small_pill("CorePulseButton", "PULSE", 68, 23, 0)
	_core_btn_pulse.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_core_btn_pulse.pressed.connect(func() -> void: _on_core_selected("pulse"))
	core_row.add_child(_core_btn_pulse)

	_core_btn_harvester = _make_small_pill("CoreHarvesterButton", "HARVESTER", 68, 23, 0)
	_core_btn_harvester.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_core_btn_harvester.pressed.connect(func() -> void: _on_core_selected("harvester"))
	core_row.add_child(_core_btn_harvester)

	_core_btn_slam = _make_small_pill("CoreSlamButton", "SLAM", 68, 23, 0)
	_core_btn_slam.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_core_btn_slam.pressed.connect(func() -> void: _on_core_selected("slam"))
	core_row.add_child(_core_btn_slam)

	_core_summary_label = Label.new()
	_core_summary_label.name = "CoreSummaryLabel"
	_core_summary_label.text = "+1 Charge • +25% Perfect Energy"
	_core_summary_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_core_summary_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_core_summary_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_core_summary_label.add_theme_font_size_override("font_size", 23)
	_core_summary_label.add_theme_color_override("font_color", Color(0.56, 0.88, 0.94, 0.94))
	core_box.add_child(_core_summary_label)

	# Dedicated Store Filter Bar: ALL | AFFORDABLE | FLIGHT | ROCKETS | IDLE
	var filter_row := HBoxContainer.new()
	filter_row.name = "UpgradeFilterBar"
	filter_row.add_theme_constant_override("separation", 6)
	_upgrades_section.add_child(filter_row)

	var filter_defs := [
		["all", "FilterAllButton", "ALL", 0.78],
		["affordable", "FilterAffordableButton", "AFFORDABLE", 1.65],
		["flight", "FilterFlightButton", "FLIGHT", 0.95],
		["rockets", "FilterRocketsButton", "ROCKETS", 1.12],
		["idle", "FilterIdleButton", "IDLE", 0.85],
	]
	for fd in filter_defs:
		var f_key: String = fd[0]
		var f_btn := _make_small_pill(String(fd[1]), String(fd[2]), 66, UIStyle.FONT_CAPTION, 0)
		f_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		f_btn.size_flags_stretch_ratio = float(fd[3])
		f_btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		f_btn.pressed.connect(func() -> void: set_upgrade_filter(f_key))
		filter_row.add_child(f_btn)
		_filter_buttons[f_key] = f_btn

	_upgrades_pane = SmoothScroll.new()
	_upgrades_pane.name = "UpgradeScroll"
	_upgrades_pane.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_upgrades_pane.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_upgrades_pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_upgrades_section.add_child(_upgrades_pane)

	var up_pad := _make_scroll_pad()
	_upgrades_pane.add_child(up_pad)

	_card_list = VBoxContainer.new()
	_card_list.name = "UpgradeCardList"
	_card_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_card_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_list.add_theme_constant_override("separation", 14)
	up_pad.add_child(_card_list)

	_upgrades_empty_label = Label.new()
	_upgrades_empty_label.name = "UpgradesEmptyLabel"
	_upgrades_empty_label.text = "No affordable upgrades yet — climb to earn Energy or switch to ALL"
	_upgrades_empty_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_upgrades_empty_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_upgrades_empty_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_upgrades_empty_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_upgrades_empty_label.add_theme_color_override("font_color", Color(0.82, 0.76, 0.94, 0.88))
	_upgrades_empty_label.visible = false
	_card_list.add_child(_upgrades_empty_label)

	_sync_card_count(10)

	# LAB pane: Daily Resonance + Overdrive Boost + 10 Real-Time Research Lab projects
	_lab_pane = SmoothScroll.new()
	_lab_pane.name = "LabScroll"
	_lab_pane.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_lab_pane.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_lab_pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_lab_pane.visible = false
	root_vbox.add_child(_lab_pane)

	var lab_pad := _make_scroll_pad()
	_lab_pane.add_child(lab_pad)

	_lab_vbox = VBoxContainer.new()
	_lab_vbox.name = "LabCardList"
	_lab_vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	_lab_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_lab_vbox.add_theme_constant_override("separation", 14)
	lab_pad.add_child(_lab_vbox)

	_lab_vbox.add_child(_build_daily_resonance_card())
	_lab_vbox.add_child(_build_lab_header_card())

	var lab_filter_row := HBoxContainer.new()
	lab_filter_row.name = "LabFilterBar"
	lab_filter_row.mouse_filter = Control.MOUSE_FILTER_PASS
	lab_filter_row.add_theme_constant_override("separation", 10)
	_lab_vbox.add_child(lab_filter_row)

	var lab_f_lbl := Label.new()
	lab_f_lbl.text = "SHOW:"
	lab_f_lbl.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	lab_f_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
	lab_f_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	lab_f_lbl.add_theme_color_override("font_color", Color(0.84, 0.80, 0.94, 0.90))
	lab_filter_row.add_child(lab_f_lbl)

	_lab_filter_all_btn = _make_small_pill("LabFilterAllButton", "ALL", 64, UIStyle.FONT_CAPTION, 0)
	_lab_filter_all_btn.mouse_filter = Control.MOUSE_FILTER_PASS
	_lab_filter_all_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_lab_filter_all_btn.pressed.connect(func() -> void: set_lab_filter("all"))
	lab_filter_row.add_child(_lab_filter_all_btn)

	_lab_filter_act_btn = _make_small_pill("LabFilterActionableButton", "ACTIONABLE", 64, UIStyle.FONT_CAPTION, 0)
	_lab_filter_act_btn.mouse_filter = Control.MOUSE_FILTER_PASS
	_lab_filter_act_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_lab_filter_act_btn.pressed.connect(func() -> void: set_lab_filter("actionable"))
	lab_filter_row.add_child(_lab_filter_act_btn)

	_lab_empty_label = Label.new()
	_lab_empty_label.name = "LabEmptyLabel"
	_lab_empty_label.text = "★ All Research Lab projects completed!"
	_lab_empty_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_lab_empty_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_lab_empty_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_lab_empty_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_lab_empty_label.add_theme_color_override("font_color", Color(0.56, 0.94, 0.86, 0.92))
	_lab_empty_label.visible = false
	_lab_vbox.add_child(_lab_empty_label)

	# PRESTIGE pane: Horizon Shift Card + Permanent Starlight UpgradeCards + Constellations + Cosmic Fold
	_prestige_pane = SmoothScroll.new()
	_prestige_pane.name = "PrestigeScroll"
	_prestige_pane.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_prestige_pane.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_prestige_pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_prestige_pane.visible = false
	root_vbox.add_child(_prestige_pane)

	var pre_pad := _make_scroll_pad()
	_prestige_pane.add_child(pre_pad)

	_prestige_vbox = VBoxContainer.new()
	_prestige_vbox.name = "PrestigeCardList"
	_prestige_vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	_prestige_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_prestige_vbox.add_theme_constant_override("separation", 16)
	pre_pad.add_child(_prestige_vbox)

	_prestige_vbox.add_child(_build_horizon_shift_card())
	_prestige_card_list = VBoxContainer.new()
	_prestige_card_list.name = "StarlightCardList"
	_prestige_card_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_prestige_card_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_prestige_card_list.add_theme_constant_override("separation", 14)
	_prestige_vbox.add_child(_prestige_card_list)
	_sync_prestige_card_count(6)

	_prestige_vbox.add_child(_build_constellations_banner())
	_constellations_list = VBoxContainer.new()
	_constellations_list.name = "ConstellationsCardList"
	_constellations_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_constellations_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_constellations_list.add_theme_constant_override("separation", 12)
	_prestige_vbox.add_child(_constellations_list)

	_prestige_vbox.add_child(_build_cosmic_fold_card())
	_void_relic_list = VBoxContainer.new()
	_void_relic_list.name = "VoidRelicCardList"
	_void_relic_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_void_relic_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_void_relic_list.add_theme_constant_override("separation", 14)
	_prestige_vbox.add_child(_void_relic_list)
	_sync_void_relic_card_count(4)

	# GOALS pane: Cosmic Bounties + 5-Stage Astral Beacon + 6 Cosmic Challenges + 10 Permanent Milestones
	_milestones_pane = SmoothScroll.new()
	_milestones_pane.name = "MilestonesScroll"
	_milestones_pane.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_milestones_pane.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_milestones_pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_milestones_pane.visible = false
	root_vbox.add_child(_milestones_pane)

	var goals_pad := _make_scroll_pad()
	_milestones_pane.add_child(goals_pad)

	_milestones_vbox = VBoxContainer.new()
	_milestones_vbox.name = "MilestoneList"
	_milestones_vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	_milestones_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_milestones_vbox.add_theme_constant_override("separation", 14)
	goals_pad.add_child(_milestones_vbox)

	var goals_filter_row := HBoxContainer.new()
	goals_filter_row.name = "GoalsFilterBar"
	goals_filter_row.mouse_filter = Control.MOUSE_FILTER_PASS
	goals_filter_row.add_theme_constant_override("separation", 10)
	_milestones_vbox.add_child(goals_filter_row)

	var goals_f_lbl := Label.new()
	goals_f_lbl.text = "SHOW:"
	goals_f_lbl.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	goals_f_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
	goals_f_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	goals_f_lbl.add_theme_color_override("font_color", Color(0.84, 0.80, 0.94, 0.90))
	goals_filter_row.add_child(goals_f_lbl)

	_goals_filter_all_btn = _make_small_pill("GoalsFilterAllButton", "ALL", 64, UIStyle.FONT_CAPTION, 0)
	_goals_filter_all_btn.mouse_filter = Control.MOUSE_FILTER_PASS
	_goals_filter_all_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_goals_filter_all_btn.pressed.connect(func() -> void: set_goals_filter("all"))
	goals_filter_row.add_child(_goals_filter_all_btn)

	_goals_filter_act_btn = _make_small_pill("GoalsFilterActionableButton", "ACTIONABLE", 64, UIStyle.FONT_CAPTION, 0)
	_goals_filter_act_btn.mouse_filter = Control.MOUSE_FILTER_PASS
	_goals_filter_act_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_goals_filter_act_btn.pressed.connect(func() -> void: set_goals_filter("actionable"))
	goals_filter_row.add_child(_goals_filter_act_btn)

	_milestones_vbox.add_child(_build_bounties_banner())
	_bounties_list = VBoxContainer.new()
	_bounties_list.name = "BountiesList"
	_bounties_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_bounties_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_bounties_list.add_theme_constant_override("separation", 12)
	_milestones_vbox.add_child(_bounties_list)

	_milestones_vbox.add_child(_build_astral_beacon_card())
	_milestones_vbox.add_child(_build_challenges_banner())
	_challenges_list = VBoxContainer.new()
	_challenges_list.name = "ChallengesList"
	_challenges_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_challenges_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_challenges_list.add_theme_constant_override("separation", 12)
	_milestones_vbox.add_child(_challenges_list)

	_milestones_vbox.add_child(_build_milestone_summary_banner())
	_milestones_list = VBoxContainer.new()
	_milestones_list.name = "MilestonesCardsList"
	_milestones_list.mouse_filter = Control.MOUSE_FILTER_PASS
	_milestones_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_milestones_list.add_theme_constant_override("separation", 12)
	_milestones_vbox.add_child(_milestones_list)

	_refresh_bulk_styles()
	_refresh_tab_styles()


func _make_scroll_pad() -> MarginContainer:
	var pad := MarginContainer.new()
	pad.mouse_filter = Control.MOUSE_FILTER_PASS
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_theme_constant_override("margin_right", 10)
	return pad


func _build_tab_and_pill_styles(pal: Dictionary) -> void:
	var p_bg: Color = pal["accent_primary_bg"]
	var p_bdr: Color = pal["accent_primary"]
	var d_bg: Color = pal["card_dim_bg"]
	var d_bdr: Color = pal["border_muted"]

	_tab_upgrades_active = UIStyle.make_glass_style(p_bg, p_bdr, 16, 6, 10)
	_tab_upgrades_hover = UIStyle.make_glass_style(p_bg.lightened(0.08), p_bdr.lightened(0.10), 16, 6, 10)
	_tab_upgrades_pressed = UIStyle.make_glass_style(p_bg.darkened(0.08), p_bdr, 16, 6, 10)
	_tab_upgrades_alert = UIStyle.make_glass_style(Color(0.09, 0.16, 0.28, 0.90), Color(0.50, 0.88, 0.94, 0.84), 16, 6, 10)

	var l_bg := Color(0.09, 0.24, 0.28, 0.95)
	var l_bdr := Color(0.52, 0.90, 0.84, 0.90)
	_tab_lab_active = UIStyle.make_glass_style(l_bg, l_bdr, 16, 6, 10)
	_tab_lab_hover = UIStyle.make_glass_style(l_bg.lightened(0.08), l_bdr.lightened(0.10), 16, 6, 10)
	_tab_lab_pressed = UIStyle.make_glass_style(l_bg.darkened(0.08), l_bdr, 16, 6, 10)
	_tab_lab_alert = UIStyle.make_glass_style(Color(0.09, 0.17, 0.24, 0.90), Color(0.52, 0.90, 0.84, 0.84), 16, 6, 10)

	var pr_bg := Color(0.25, 0.12, 0.29, 0.95)
	var pr_bdr := Color(0.96, 0.80, 0.52, 0.92)
	_tab_prestige_active = UIStyle.make_glass_style(pr_bg, pr_bdr, 16, 6, 10)
	_tab_prestige_hover = UIStyle.make_glass_style(pr_bg.lightened(0.08), pr_bdr.lightened(0.10), 16, 6, 10)
	_tab_prestige_pressed = UIStyle.make_glass_style(pr_bg.darkened(0.08), pr_bdr, 16, 6, 10)
	_tab_prestige_alert = UIStyle.make_glass_style(Color(0.19, 0.095, 0.25, 0.90), Color(0.96, 0.80, 0.52, 0.86), 16, 6, 10)

	var g_bg := Color(0.17, 0.11, 0.33, 0.95)
	var g_bdr := Color(0.76, 0.64, 0.98, 0.90)
	_tab_milestones_active = UIStyle.make_glass_style(g_bg, g_bdr, 16, 6, 10)
	_tab_milestones_hover = UIStyle.make_glass_style(g_bg.lightened(0.08), g_bdr.lightened(0.10), 16, 6, 10)
	_tab_milestones_pressed = UIStyle.make_glass_style(g_bg.darkened(0.08), g_bdr, 16, 6, 10)
	_tab_goals_alert = UIStyle.make_glass_style(Color(0.15, 0.09, 0.28, 0.90), Color(0.76, 0.64, 0.98, 0.84), 16, 6, 10)

	_tab_inactive = UIStyle.make_glass_style(d_bg, d_bdr, 16, 6, 10)

	_pill_active_style = UIStyle.make_glass_style(p_bg, p_bdr, 14, 12, 8)
	_pill_active_hover = UIStyle.make_glass_style(p_bg.lightened(0.08), p_bdr.lightened(0.10), 14, 12, 8)
	_pill_active_pressed = UIStyle.make_glass_style(p_bg.darkened(0.08), p_bdr, 14, 12, 8)

	_pill_inactive_style = UIStyle.make_glass_style(d_bg, d_bdr, 14, 12, 8)
	_pill_inactive_hover = UIStyle.make_glass_style(d_bg.lightened(0.08), d_bdr.lightened(0.14), 14, 12, 8)
	_pill_inactive_pressed = UIStyle.make_glass_style(d_bg.darkened(0.08), d_bdr, 14, 12, 8)

	_filter_active_style = UIStyle.make_glass_style(p_bg, p_bdr, 14, 6, 8)
	_filter_active_hover = UIStyle.make_glass_style(p_bg.lightened(0.08), p_bdr.lightened(0.10), 14, 6, 8)
	_filter_active_pressed = UIStyle.make_glass_style(p_bg.darkened(0.08), p_bdr, 14, 6, 8)

	_filter_inactive_style = UIStyle.make_glass_style(d_bg, d_bdr, 14, 6, 8)
	_filter_inactive_hover = UIStyle.make_glass_style(d_bg.lightened(0.08), d_bdr.lightened(0.14), 14, 6, 8)
	_filter_inactive_pressed = UIStyle.make_glass_style(d_bg.darkened(0.08), d_bdr, 14, 6, 8)

	var a_bg := Color(0.26, 0.13, 0.32, 0.95)
	var a_bdr := Color(0.96, 0.80, 0.52, 0.92)
	_pill_auto_on_style = UIStyle.make_glass_style(a_bg, a_bdr, 14, 12, 8)
	_pill_auto_on_hover = UIStyle.make_glass_style(a_bg.lightened(0.08), a_bdr.lightened(0.10), 14, 12, 8)
	_pill_auto_on_pressed = UIStyle.make_glass_style(a_bg.darkened(0.08), a_bdr, 14, 12, 8)

	var c_bg: Color = pal["accent_secondary_bg"]
	var c_bdr: Color = pal["accent_secondary"]
	_pill_core_active_style = UIStyle.make_glass_style(c_bg, c_bdr, 14, 12, 8)
	_pill_core_active_hover = UIStyle.make_glass_style(c_bg.lightened(0.08), c_bdr.lightened(0.10), 14, 12, 8)
	_pill_core_active_pressed = UIStyle.make_glass_style(c_bg.darkened(0.08), c_bdr, 14, 12, 8)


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
	_theme_id = clampi(theme_id, 0, 3)
	var pal := UIStyle.get_palette(_theme_id)
	if _modal_style != null:
		_modal_style.bg_color = pal["panel_bg"]
		_modal_style.border_color = pal["border"]
	if _energy_pill_style != null:
		_energy_pill_style.bg_color = pal["accent_primary_bg"]
		_energy_pill_style.border_color = pal["accent_primary"]
	_build_tab_and_pill_styles(pal)
	_refresh_tab_styles()
	_refresh_bulk_styles()


func _build_daily_resonance_card() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "DailyResonanceCard"
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.13, 0.08, 0.24, 0.94),
		Color(0.96, 0.80, 0.52, 0.78),
		20,
		22,
		18
	))
	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	vbox.add_theme_constant_override("separation", 12)
	panel.add_child(vbox)

	var top_row := HBoxContainer.new()
	top_row.mouse_filter = Control.MOUSE_FILTER_PASS
	top_row.add_theme_constant_override("separation", 10)
	vbox.add_child(top_row)

	_daily_title_label = Label.new()
	_daily_title_label.name = "DailyResonanceTitle"
	_daily_title_label.text = "★ DAILY RESONANCE (DAY 1/7)"
	_daily_title_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_daily_title_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_daily_title_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_daily_title_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_daily_title_label.add_theme_color_override("font_color", Color(0.98, 0.88, 0.60, 1.0))
	top_row.add_child(_daily_title_label)

	_daily_mastery_label = Label.new()
	_daily_mastery_label.name = "DailyMasteryLabel"
	_daily_mastery_label.text = "MASTERY +0% (0/10)"
	_daily_mastery_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_daily_mastery_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_daily_mastery_label.add_theme_color_override("font_color", Color(0.54, 0.90, 0.95, 0.96))
	top_row.add_child(_daily_mastery_label)

	var pips_row := HBoxContainer.new()
	pips_row.name = "DailyStreakPips"
	pips_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pips_row.add_theme_constant_override("separation", 8)
	vbox.add_child(pips_row)

	_daily_pip_styles.clear()
	_daily_pip_labels.clear()
	for i in range(7):
		var pip := PanelContainer.new()
		pip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		pip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		pip.custom_minimum_size = Vector2(0, 52)
		var p_style := UIStyle.make_glass_style(Color(0.10, 0.055, 0.195, 0.88), Color(0.48, 0.32, 0.66, 0.48), 12, 4, 8)
		pip.add_theme_stylebox_override("panel", p_style)
		var lbl := Label.new()
		lbl.text = "D%d" % (i + 1)
		lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
		lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
		lbl.add_theme_color_override("font_color", Color(0.82, 0.76, 0.94, 0.86))
		pip.add_child(lbl)
		pips_row.add_child(pip)
		_daily_pip_styles.append(p_style)
		_daily_pip_labels.append(lbl)

	_daily_preview_label = Label.new()
	_daily_preview_label.name = "DailyPreviewLabel"
	_daily_preview_label.text = "Today's Gift: +20m Energy • +1h Overdrive"
	_daily_preview_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_daily_preview_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_daily_preview_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_daily_preview_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_daily_preview_label.add_theme_color_override("font_color", Color(0.90, 0.94, 0.99, 0.94))
	vbox.add_child(_daily_preview_label)

	_daily_claim_button = Button.new()
	_daily_claim_button.name = "DailyClaimButton"
	_daily_claim_button.mouse_filter = Control.MOUSE_FILTER_PASS
	_daily_claim_button.text = "CLAIM DAY 1 GIFT ★"
	_daily_claim_button.custom_minimum_size = Vector2(0, 88)
	_daily_claim_button.focus_mode = Control.FOCUS_NONE
	_daily_claim_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_daily_claim_button.add_theme_font_override("font", UIStyle.get_font_bold())
	_daily_claim_button.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	UIStyle.apply_button_states(
		_daily_claim_button,
		Color(0.30, 0.14, 0.32, 0.96),
		Color(0.97, 0.84, 0.54, 0.94),
		16,
		16,
		10,
		Color(0.99, 0.95, 0.82, 1.0)
	)
	_daily_claim_button.pressed.connect(func() -> void:
		if not _daily_claim_button.disabled:
			daily_claim_requested.emit()
	)
	vbox.add_child(_daily_claim_button)

	return panel


func _build_lab_header_card() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "LabHeaderCard"
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.09, 0.16, 0.24, 0.92),
		Color(0.52, 0.90, 0.86, 0.74),
		20,
		22,
		18
	))
	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	vbox.add_theme_constant_override("separation", 12)
	panel.add_child(vbox)

	_lab_summary_label = Label.new()
	_lab_summary_label.name = "LabSummaryLabel"
	_lab_summary_label.text = "RESEARCH LAB  •  SLOTS 0 / 1  •  0 / 10 DONE"
	_lab_summary_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_lab_summary_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_lab_summary_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_lab_summary_label.add_theme_font_size_override("font_size", 25)
	_lab_summary_label.add_theme_color_override("font_color", Color(0.86, 0.98, 0.96, 0.98))
	vbox.add_child(_lab_summary_label)

	var desc := Label.new()
	desc.text = "Projects run in real wall-clock time — even while the game is closed!"
	desc.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	desc.add_theme_font_override("font", UIStyle.get_font_regular())
	desc.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	desc.add_theme_constant_override("line_spacing", 4)
	desc.add_theme_color_override("font_color", Color(0.80, 0.88, 0.95, 0.88))
	vbox.add_child(desc)

	_overdrive_button = Button.new()
	_overdrive_button.name = "OverdriveButton"
	_overdrive_button.mouse_filter = Control.MOUSE_FILTER_PASS
	_overdrive_button.text = "⚡ ACTIVATE +2h OVERDRIVE (+50% ENERGY)"
	_overdrive_button.custom_minimum_size = Vector2(0, 88)
	_overdrive_button.focus_mode = Control.FOCUS_NONE
	_overdrive_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_overdrive_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_overdrive_button.add_theme_font_override("font", UIStyle.get_font_bold())
	_overdrive_button.add_theme_font_size_override("font_size", 25)
	UIStyle.apply_button_states(
		_overdrive_button,
		Color(0.28, 0.13, 0.34, 0.95),
		Color(0.96, 0.80, 0.52, 0.92),
		16,
		16,
		10,
		Color(0.99, 0.94, 0.80, 1.0),
		Color(0.11, 0.06, 0.20, 0.80),
		Color(0.56, 0.44, 0.70, 0.52),
		Color(0.96, 0.84, 0.58, 0.92)
	)
	_overdrive_button.pressed.connect(func() -> void:
		if not _overdrive_button.disabled:
			overdrive_requested.emit()
	)
	vbox.add_child(_overdrive_button)

	return panel


func _sync_research_rows(target_count: int) -> void:
	while _research_rows.size() < target_count:
		var panel := PanelContainer.new()
		panel.name = "ResearchCard%d" % _research_rows.size()
		panel.mouse_filter = Control.MOUSE_FILTER_PASS
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var style := UIStyle.make_glass_style(
			Color(0.105, 0.055, 0.205, 0.88),
			Color(0.48, 0.30, 0.66, 0.50),
			18,
			22,
			16
		)
		panel.add_theme_stylebox_override("panel", style)

		var hbox := HBoxContainer.new()
		hbox.mouse_filter = Control.MOUSE_FILTER_PASS
		hbox.add_theme_constant_override("separation", 16)
		panel.add_child(hbox)

		var left := VBoxContainer.new()
		left.mouse_filter = Control.MOUSE_FILTER_PASS
		left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		left.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		left.add_theme_constant_override("separation", 8)
		hbox.add_child(left)

		var title_row := HBoxContainer.new()
		title_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		title_row.add_theme_constant_override("separation", 10)
		left.add_child(title_row)

		var name_lbl := Label.new()
		name_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		name_lbl.add_theme_font_override("font", UIStyle.get_font_bold())
		name_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
		title_row.add_child(name_lbl)

		var time_lbl := Label.new()
		time_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
		time_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
		time_lbl.add_theme_color_override("font_color", Color(0.56, 0.92, 0.88, 0.94))
		title_row.add_child(time_lbl)

		var desc_lbl := Label.new()
		desc_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		desc_lbl.add_theme_font_override("font", UIStyle.get_font_regular())
		desc_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
		desc_lbl.add_theme_constant_override("line_spacing", 4)
		desc_lbl.add_theme_color_override("font_color", Color(0.84, 0.78, 0.94, 0.88))
		left.add_child(desc_lbl)

		var bar := ProgressBar.new()
		bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
		bar.custom_minimum_size = Vector2(0, 10)
		bar.show_percentage = false
		bar.min_value = 0.0
		bar.max_value = 1.0
		var bar_bg := StyleBoxFlat.new()
		bar_bg.bg_color = Color(0.14, 0.075, 0.24, 0.90)
		bar_bg.set_corner_radius_all(5)
		var bar_fill := StyleBoxFlat.new()
		bar_fill.bg_color = Color(0.50, 0.92, 0.86, 0.92)
		bar_fill.set_corner_radius_all(5)
		bar.add_theme_stylebox_override("background", bar_bg)
		bar.add_theme_stylebox_override("fill", bar_fill)
		left.add_child(bar)

		var btn := Button.new()
		btn.name = "ResearchActionButton"
		btn.mouse_filter = Control.MOUSE_FILTER_PASS
		btn.custom_minimum_size = Vector2(196, 90)
		btn.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		btn.focus_mode = Control.FOCUS_NONE
		btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
		btn.add_theme_font_override("font", UIStyle.get_font_semibold())
		btn.add_theme_font_size_override("font_size", 23)
		UIStyle.apply_button_states(
			btn,
			Color(0.09, 0.24, 0.31, 0.95),
			Color(0.50, 0.90, 0.86, 0.92),
			14,
			12,
			8,
			Color(0.95, 0.99, 0.99, 1.0)
		)
		var row_idx := _research_rows.size()
		btn.pressed.connect(func() -> void: _on_research_row_pressed(row_idx))
		hbox.add_child(btn)

		_lab_vbox.add_child(panel)
		_research_rows.append({
			"key": "",
			"status": "locked",
			"panel": panel,
			"style": style,
			"name_lbl": name_lbl,
			"time_lbl": time_lbl,
			"desc_lbl": desc_lbl,
			"bar": bar,
			"bar_fill": bar_fill,
			"btn": btn,
		})
	while _research_rows.size() > target_count:
		var removed: Dictionary = _research_rows.pop_back()
		(removed["panel"] as Control).queue_free()


func _on_research_row_pressed(row_idx: int) -> void:
	if row_idx >= 0 and row_idx < _research_rows.size():
		var key := String(_research_rows[row_idx].get("key", ""))
		if not key.is_empty():
			research_requested.emit(key)


func _build_milestone_summary_banner() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "MilestoneSummaryBanner"
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.14, 0.08, 0.26, 0.92),
		Color(0.76, 0.64, 0.98, 0.70),
		18,
		22,
		16
	))
	_milestone_summary_label = Label.new()
	_milestone_summary_label.name = "MilestoneSummaryLabel"
	_milestone_summary_label.text = "MILESTONES 0 / 10  •  PERMANENT BONUS: 1.00x ENERGY"
	_milestone_summary_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_milestone_summary_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_milestone_summary_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_milestone_summary_label.add_theme_font_size_override("font_size", 25)
	_milestone_summary_label.add_theme_color_override("font_color", Color(0.95, 0.90, 1.0, 0.98))
	panel.add_child(_milestone_summary_label)
	return panel


func _build_horizon_shift_card() -> PanelContainer:
	var card := PanelContainer.new()
	card.name = "HorizonShiftCard"
	card.mouse_filter = Control.MOUSE_FILTER_PASS
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.14, 0.065, 0.225, 0.92),
		Color(0.96, 0.80, 0.52, 0.74),
		20,
		24,
		20
	))

	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	vbox.add_theme_constant_override("separation", 12)
	card.add_child(vbox)

	var top_row := HBoxContainer.new()
	top_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top_row.add_theme_constant_override("separation", 12)
	vbox.add_child(top_row)

	var title := Label.new()
	title.text = "HORIZON SHIFT"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", UIStyle.FONT_H2)
	title.add_theme_color_override("font_color", Color(0.98, 0.86, 0.62, 1.0))
	top_row.add_child(title)

	var shards_pill := PanelContainer.new()
	shards_pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	shards_pill.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	shards_pill.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.24, 0.13, 0.22, 0.94),
		Color(0.96, 0.80, 0.52, 0.82),
		14,
		16,
		8
	))
	top_row.add_child(shards_pill)

	_shards_pill_label = Label.new()
	_shards_pill_label.name = "StoreShardsLabel"
	_shards_pill_label.text = "★ 0"
	_shards_pill_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_shards_pill_label.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	_shards_pill_label.add_theme_color_override("font_color", Color(0.98, 0.85, 0.54, 1.0))
	shards_pill.add_child(_shards_pill_label)

	var desc := Label.new()
	desc.text = "Reset Energy & run upgrades to earn permanent Starlight Shards. Sky Zones, Milestones & Lifetime Best stay unlocked!"
	desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	desc.add_theme_font_override("font", UIStyle.get_font_regular())
	desc.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	desc.add_theme_constant_override("line_spacing", 4)
	desc.add_theme_color_override("font_color", Color(0.88, 0.80, 0.96, 0.92))
	vbox.add_child(desc)

	_prestige_status_label = Label.new()
	_prestige_status_label.name = "PrestigeStatusLabel"
	_prestige_status_label.text = "Run Peak: 0.0m / 2.5km"
	_prestige_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_prestige_status_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_prestige_status_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_prestige_status_label.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.96))
	vbox.add_child(_prestige_status_label)

	_prestige_button = Button.new()
	_prestige_button.name = "PrestigeButton"
	_prestige_button.mouse_filter = Control.MOUSE_FILTER_PASS
	_prestige_button.text = "REACH 2.5km TO SHIFT"
	_prestige_button.custom_minimum_size = Vector2(0, 92)
	_prestige_button.focus_mode = Control.FOCUS_NONE
	_prestige_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_prestige_button.add_theme_font_override("font", UIStyle.get_font_bold())
	_prestige_button.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	UIStyle.apply_button_states(
		_prestige_button,
		Color(0.34, 0.13, 0.30, 0.95),
		Color(0.96, 0.80, 0.52, 0.94),
		16,
		20,
		12,
		Color(0.99, 0.94, 0.80, 1.0)
	)
	_prestige_button.disabled = true
	_prestige_button.pressed.connect(_on_prestige_button_pressed)
	vbox.add_child(_prestige_button)

	return card


func _make_tab_button(node_name: String, label_text: String) -> Button:
	var btn := Button.new()
	btn.name = node_name
	btn.text = label_text
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn.custom_minimum_size = Vector2(0, 84)
	btn.focus_mode = Control.FOCUS_NONE
	btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_override("font", UIStyle.get_font_semibold())
	btn.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	btn.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
	return btn


func _make_small_pill(
	node_name: String,
	label_text: String,
	min_h: int = 68,
	font_sz: int = 23,
	min_w: int = 84
) -> Button:
	var btn := Button.new()
	btn.name = node_name
	btn.text = label_text
	btn.custom_minimum_size = Vector2(min_w, min_h)
	btn.focus_mode = Control.FOCUS_NONE
	btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_override("font", UIStyle.get_font_semibold())
	btn.add_theme_font_size_override("font_size", font_sz)
	btn.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
	return btn


func _sync_card_count(target_count: int) -> void:
	while _cards.size() < target_count:
		var card := UpgradeCard.new()
		card.name = "UpgradeCard%d" % _cards.size()
		card.purchase_requested.connect(_on_card_purchase_requested)
		_card_list.add_child(card)
		_cards.append(card)
	while _cards.size() > target_count:
		var removed: UpgradeCard = _cards.pop_back()
		removed.queue_free()


func _sync_prestige_card_count(target_count: int) -> void:
	while _prestige_cards.size() < target_count:
		var card := UpgradeCard.new()
		card.name = "PrestigeUpgradeCard%d" % _prestige_cards.size()
		card.purchase_requested.connect(_on_prestige_card_purchase_requested)
		_prestige_card_list.add_child(card)
		_prestige_cards.append(card)
	while _prestige_cards.size() > target_count:
		var removed: UpgradeCard = _prestige_cards.pop_back()
		removed.queue_free()


func _sync_void_relic_card_count(target_count: int) -> void:
	while _void_relic_cards.size() < target_count:
		var card := UpgradeCard.new()
		card.name = "VoidRelicCard%d" % _void_relic_cards.size()
		card.purchase_requested.connect(_on_void_relic_purchase_requested)
		_void_relic_list.add_child(card)
		_void_relic_cards.append(card)
	while _void_relic_cards.size() > target_count:
		var removed: UpgradeCard = _void_relic_cards.pop_back()
		removed.queue_free()


func _build_constellations_banner() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "ConstellationsSummaryBanner"
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.11, 0.08, 0.25, 0.94),
		Color(0.60, 0.86, 0.96, 0.76),
		18,
		22,
		16
	))
	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	vbox.add_theme_constant_override("separation", 6)
	panel.add_child(vbox)

	_constellations_summary_label = Label.new()
	_constellations_summary_label.name = "ConstellationsSummaryLabel"
	_constellations_summary_label.text = "✦ STARLIGHT CONSTELLATIONS  (0 / 6)"
	_constellations_summary_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_constellations_summary_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_constellations_summary_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_constellations_summary_label.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
	_constellations_summary_label.add_theme_color_override("font_color", Color(0.88, 0.96, 1.0, 0.98))
	vbox.add_child(_constellations_summary_label)

	var sub := Label.new()
	sub.text = "Permanent build synergies unlocked with Starlight Shards — persist across Horizon Shifts & Cosmic Folds!"
	sub.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	sub.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sub.add_theme_font_override("font", UIStyle.get_font_regular())
	sub.add_theme_font_size_override("font_size", 23)
	sub.add_theme_constant_override("line_spacing", 4)
	sub.add_theme_color_override("font_color", Color(0.80, 0.86, 0.96, 0.88))
	vbox.add_child(sub)
	return panel


func _sync_constellation_rows(target_count: int) -> void:
	while _constellation_rows.size() < target_count:
		var idx := _constellation_rows.size()
		var panel := PanelContainer.new()
		panel.name = "ConstellationCard%d" % idx
		panel.mouse_filter = Control.MOUSE_FILTER_PASS
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var style := UIStyle.make_glass_style(
			Color(0.105, 0.06, 0.22, 0.88),
			Color(0.48, 0.34, 0.72, 0.50),
			18,
			22,
			16
		)
		panel.add_theme_stylebox_override("panel", style)

		var hbox := HBoxContainer.new()
		hbox.mouse_filter = Control.MOUSE_FILTER_PASS
		hbox.add_theme_constant_override("separation", 16)
		panel.add_child(hbox)

		var left := VBoxContainer.new()
		left.mouse_filter = Control.MOUSE_FILTER_IGNORE
		left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		left.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		left.add_theme_constant_override("separation", 6)
		hbox.add_child(left)

		var name_lbl := Label.new()
		name_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		name_lbl.add_theme_font_override("font", UIStyle.get_font_bold())
		name_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
		left.add_child(name_lbl)

		var desc_lbl := Label.new()
		desc_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		desc_lbl.add_theme_font_override("font", UIStyle.get_font_regular())
		desc_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
		desc_lbl.add_theme_constant_override("line_spacing", 4)
		desc_lbl.add_theme_color_override("font_color", Color(0.84, 0.80, 0.95, 0.90))
		left.add_child(desc_lbl)

		var btn := Button.new()
		btn.name = "ConstellationBuyButton%d" % idx
		btn.mouse_filter = Control.MOUSE_FILTER_PASS
		btn.custom_minimum_size = Vector2(196, 90)
		btn.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		btn.focus_mode = Control.FOCUS_NONE
		btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
		btn.add_theme_font_override("font", UIStyle.get_font_semibold())
		btn.add_theme_font_size_override("font_size", 23)
		UIStyle.apply_button_states(
			btn,
			Color(0.24, 0.14, 0.38, 0.96),
			Color(0.96, 0.82, 0.52, 0.94),
			14,
			10,
			8,
			Color(0.99, 0.94, 0.80, 1.0)
		)
		btn.pressed.connect(func() -> void: _on_constellation_row_pressed(idx))
		hbox.add_child(btn)

		_constellations_list.add_child(panel)
		_constellation_rows.append({
			"key": "",
			"panel": panel,
			"style": style,
			"name_lbl": name_lbl,
			"desc_lbl": desc_lbl,
			"btn": btn,
		})
	while _constellation_rows.size() > target_count:
		var removed: Dictionary = _constellation_rows.pop_back()
		(removed["panel"] as Control).queue_free()


func _on_constellation_row_pressed(idx: int) -> void:
	if idx >= 0 and idx < _constellation_rows.size():
		var row: Dictionary = _constellation_rows[idx]
		var btn: Button = row["btn"]
		if not btn.disabled:
			var key := String(row.get("key", ""))
			if not key.is_empty():
				constellation_selected.emit(key)


func _build_cosmic_fold_card() -> PanelContainer:
	var card := PanelContainer.new()
	card.name = "CosmicFoldCard"
	card.mouse_filter = Control.MOUSE_FILTER_PASS
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.115, 0.065, 0.245, 0.94),
		Color(0.76, 0.62, 0.98, 0.78),
		20,
		24,
		20
	))

	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	vbox.add_theme_constant_override("separation", 12)
	card.add_child(vbox)

	var top_row := HBoxContainer.new()
	top_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top_row.add_theme_constant_override("separation", 12)
	vbox.add_child(top_row)

	var title := Label.new()
	title.text = "COSMIC FOLD"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", UIStyle.FONT_H2)
	title.add_theme_color_override("font_color", Color(0.86, 0.78, 1.0, 1.0))
	top_row.add_child(title)

	var prisms_pill := PanelContainer.new()
	prisms_pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	prisms_pill.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	prisms_pill.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.17, 0.095, 0.31, 0.94),
		Color(0.76, 0.62, 0.98, 0.84),
		14,
		16,
		8
	))
	top_row.add_child(prisms_pill)

	_prisms_pill_label = Label.new()
	_prisms_pill_label.name = "StorePrismsLabel"
	_prisms_pill_label.text = "◈ 0"
	_prisms_pill_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_prisms_pill_label.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	_prisms_pill_label.add_theme_color_override("font_color", Color(0.86, 0.76, 1.0, 1.0))
	prisms_pill.add_child(_prisms_pill_label)

	var desc := Label.new()
	desc.text = "2nd-Layer Prestige at 1.00Mm+. Reset Starlight Shards & runs to forge Void Prisms (◈) for permanent Echo Orb & Chrono Lab Relics."
	desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	desc.add_theme_font_override("font", UIStyle.get_font_regular())
	desc.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	desc.add_theme_constant_override("line_spacing", 4)
	desc.add_theme_color_override("font_color", Color(0.86, 0.82, 0.96, 0.90))
	vbox.add_child(desc)

	_cosmic_fold_status_label = Label.new()
	_cosmic_fold_status_label.name = "CosmicFoldStatusLabel"
	_cosmic_fold_status_label.text = "Best Altitude: 0.0m / 1.00Mm"
	_cosmic_fold_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_cosmic_fold_status_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_cosmic_fold_status_label.add_theme_font_size_override("font_size", 25)
	_cosmic_fold_status_label.add_theme_color_override("font_color", Color(0.56, 0.90, 0.96, 0.96))
	vbox.add_child(_cosmic_fold_status_label)

	_cosmic_fold_button = Button.new()
	_cosmic_fold_button.name = "CosmicFoldButton"
	_cosmic_fold_button.mouse_filter = Control.MOUSE_FILTER_PASS
	_cosmic_fold_button.text = "REACH 1.00Mm TO FOLD"
	_cosmic_fold_button.custom_minimum_size = Vector2(0, 90)
	_cosmic_fold_button.focus_mode = Control.FOCUS_NONE
	_cosmic_fold_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_cosmic_fold_button.add_theme_font_override("font", UIStyle.get_font_bold())
	_cosmic_fold_button.add_theme_font_size_override("font_size", 27)
	UIStyle.apply_button_states(
		_cosmic_fold_button,
		Color(0.24, 0.13, 0.42, 0.96),
		Color(0.76, 0.64, 1.0, 0.94),
		16,
		20,
		10,
		Color(0.95, 0.92, 1.0, 1.0)
	)
	_cosmic_fold_button.disabled = true
	_cosmic_fold_button.pressed.connect(func() -> void:
		if not _cosmic_fold_button.disabled:
			cosmic_fold_requested.emit()
	)
	vbox.add_child(_cosmic_fold_button)

	return card


func _build_bounties_banner() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "BountiesSummaryBanner"
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.09, 0.16, 0.24, 0.94),
		Color(0.52, 0.90, 0.86, 0.78),
		18,
		22,
		16
	))
	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	vbox.add_theme_constant_override("separation", 6)
	panel.add_child(vbox)

	_bounties_summary_label = Label.new()
	_bounties_summary_label.name = "BountiesSummaryLabel"
	_bounties_summary_label.text = "COSMIC BOUNTIES  •  DONE: 0  •  MASTERY +0%"
	_bounties_summary_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_bounties_summary_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_bounties_summary_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_bounties_summary_label.add_theme_font_size_override("font_size", 25)
	_bounties_summary_label.add_theme_color_override("font_color", Color(0.88, 0.99, 0.96, 0.98))
	vbox.add_child(_bounties_summary_label)

	var sub := Label.new()
	sub.text = "Every 3rd Bounty grants -10m Lab / +15m Overdrive • Every 5 grants +5% Permanent Energy!"
	sub.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	sub.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sub.add_theme_font_override("font", UIStyle.get_font_regular())
	sub.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	sub.add_theme_constant_override("line_spacing", 4)
	sub.add_theme_color_override("font_color", Color(0.78, 0.88, 0.96, 0.88))
	vbox.add_child(sub)
	return panel


func _sync_bounty_rows(target_count: int) -> void:
	while _bounty_rows.size() < target_count:
		var slot_idx := _bounty_rows.size()
		var panel := PanelContainer.new()
		panel.name = "BountyCard%d" % slot_idx
		panel.mouse_filter = Control.MOUSE_FILTER_PASS
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var style := UIStyle.make_glass_style(
			Color(0.105, 0.055, 0.205, 0.88),
			Color(0.48, 0.32, 0.66, 0.50),
			18,
			22,
			16
		)
		panel.add_theme_stylebox_override("panel", style)

		var hbox := HBoxContainer.new()
		hbox.mouse_filter = Control.MOUSE_FILTER_PASS
		hbox.add_theme_constant_override("separation", 16)
		panel.add_child(hbox)

		var left := VBoxContainer.new()
		left.mouse_filter = Control.MOUSE_FILTER_IGNORE
		left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		left.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		left.add_theme_constant_override("separation", 8)
		hbox.add_child(left)

		var top := HBoxContainer.new()
		top.mouse_filter = Control.MOUSE_FILTER_IGNORE
		top.add_theme_constant_override("separation", 10)
		left.add_child(top)

		var title_lbl := Label.new()
		title_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		title_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		title_lbl.add_theme_font_override("font", UIStyle.get_font_bold())
		title_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
		top.add_child(title_lbl)

		var prog_lbl := Label.new()
		prog_lbl.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		prog_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
		prog_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
		prog_lbl.add_theme_color_override("font_color", Color(0.56, 0.90, 0.95, 0.94))
		top.add_child(prog_lbl)

		var bar := ProgressBar.new()
		bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
		bar.custom_minimum_size = Vector2(0, 10)
		bar.show_percentage = false
		bar.min_value = 0.0
		bar.max_value = 1.0
		var bar_bg := StyleBoxFlat.new()
		bar_bg.bg_color = Color(0.14, 0.075, 0.24, 0.90)
		bar_bg.set_corner_radius_all(5)
		var bar_fill := StyleBoxFlat.new()
		bar_fill.bg_color = Color(0.50, 0.90, 0.92, 0.90)
		bar_fill.set_corner_radius_all(5)
		bar.add_theme_stylebox_override("background", bar_bg)
		bar.add_theme_stylebox_override("fill", bar_fill)
		left.add_child(bar)

		var btn := Button.new()
		btn.name = "BountyClaimButton%d" % slot_idx
		btn.mouse_filter = Control.MOUSE_FILTER_PASS
		btn.custom_minimum_size = Vector2(196, 90)
		btn.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		btn.focus_mode = Control.FOCUS_NONE
		btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
		btn.add_theme_font_override("font", UIStyle.get_font_semibold())
		btn.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
		UIStyle.apply_button_states(
			btn,
			Color(0.30, 0.14, 0.32, 0.96),
			Color(0.97, 0.84, 0.54, 0.96),
			14,
			10,
			8,
			Color(0.99, 0.94, 0.80, 1.0)
		)
		btn.pressed.connect(func() -> void: _on_bounty_row_pressed(slot_idx))
		hbox.add_child(btn)

		_bounties_list.add_child(panel)
		_bounty_rows.append({
			"panel": panel,
			"style": style,
			"title_lbl": title_lbl,
			"prog_lbl": prog_lbl,
			"bar": bar,
			"bar_fill": bar_fill,
			"btn": btn,
		})
	while _bounty_rows.size() > target_count:
		var removed: Dictionary = _bounty_rows.pop_back()
		(removed["panel"] as Control).queue_free()


func _on_bounty_row_pressed(slot_idx: int) -> void:
	if slot_idx >= 0 and slot_idx < _bounty_rows.size():
		var btn: Button = _bounty_rows[slot_idx]["btn"]
		if not btn.disabled:
			bounty_claim_requested.emit(slot_idx)


func _build_astral_beacon_card() -> PanelContainer:
	var card := PanelContainer.new()
	card.name = "AstralBeaconCard"
	card.mouse_filter = Control.MOUSE_FILTER_PASS
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.115, 0.08, 0.245, 0.94),
		Color(0.96, 0.82, 0.52, 0.82),
		20,
		24,
		20
	))

	var vbox := VBoxContainer.new()
	vbox.mouse_filter = Control.MOUSE_FILTER_PASS
	vbox.add_theme_constant_override("separation", 12)
	card.add_child(vbox)

	var top_row := HBoxContainer.new()
	top_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top_row.add_theme_constant_override("separation", 10)
	vbox.add_child(top_row)

	var title := Label.new()
	title.text = "★ ASTRAL BEACON"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	title.add_theme_font_override("font", UIStyle.get_font_bold_tracked())
	title.add_theme_font_size_override("font_size", UIStyle.FONT_STAT)
	title.add_theme_color_override("font_color", Color(0.98, 0.88, 0.60, 1.0))
	top_row.add_child(title)

	_beacon_stage_label = Label.new()
	_beacon_stage_label.name = "BeaconStageLabel"
	_beacon_stage_label.text = "STAGE 0 / 5"
	_beacon_stage_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_beacon_stage_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_beacon_stage_label.add_theme_font_size_override("font_size", 23)
	_beacon_stage_label.add_theme_color_override("font_color", Color(0.54, 0.90, 0.95, 0.96))
	top_row.add_child(_beacon_stage_label)

	_beacon_desc_label = Label.new()
	_beacon_desc_label.name = "BeaconDescLabel"
	_beacon_desc_label.text = "Endgame Monument: Construct all 5 stages (+50% Energy each) & reach 10Gm Infinite Vapor to complete Cosmic Pulse!"
	_beacon_desc_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_beacon_desc_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_beacon_desc_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_beacon_desc_label.add_theme_constant_override("line_spacing", 4)
	_beacon_desc_label.add_theme_color_override("font_color", Color(0.88, 0.84, 0.96, 0.90))
	vbox.add_child(_beacon_desc_label)

	_beacon_progress_bar = ProgressBar.new()
	_beacon_progress_bar.name = "BeaconProgressBar"
	_beacon_progress_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_beacon_progress_bar.custom_minimum_size = Vector2(0, 12)
	_beacon_progress_bar.show_percentage = false
	_beacon_progress_bar.min_value = 0.0
	_beacon_progress_bar.max_value = 5.0
	var bg := StyleBoxFlat.new()
	bg.bg_color = Color(0.14, 0.075, 0.24, 0.90)
	bg.set_corner_radius_all(6)
	var fill := StyleBoxFlat.new()
	fill.bg_color = Color(0.96, 0.80, 0.52, 0.94)
	fill.set_corner_radius_all(6)
	_beacon_progress_bar.add_theme_stylebox_override("background", bg)
	_beacon_progress_bar.add_theme_stylebox_override("fill", fill)
	vbox.add_child(_beacon_progress_bar)

	_beacon_button = Button.new()
	_beacon_button.name = "AstralBeaconButton"
	_beacon_button.mouse_filter = Control.MOUSE_FILTER_PASS
	_beacon_button.text = "BUILD STAGE 1  (1.00T ⚡)"
	_beacon_button.custom_minimum_size = Vector2(0, 88)
	_beacon_button.focus_mode = Control.FOCUS_NONE
	_beacon_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_beacon_button.add_theme_font_override("font", UIStyle.get_font_bold())
	_beacon_button.add_theme_font_size_override("font_size", 25)
	UIStyle.apply_button_states(
		_beacon_button,
		Color(0.34, 0.13, 0.30, 0.95),
		Color(0.96, 0.80, 0.52, 0.94),
		16,
		18,
		10,
		Color(0.99, 0.94, 0.80, 1.0)
	)
	_beacon_button.disabled = true
	_beacon_button.pressed.connect(func() -> void:
		if not _beacon_button.disabled:
			astral_beacon_requested.emit()
	)
	vbox.add_child(_beacon_button)

	return card


func _build_challenges_banner() -> PanelContainer:
	var panel := PanelContainer.new()
	panel.name = "ChallengesSummaryBanner"
	panel.mouse_filter = Control.MOUSE_FILTER_PASS
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	panel.add_theme_stylebox_override("panel", UIStyle.make_glass_style(
		Color(0.09, 0.16, 0.22, 0.92),
		Color(0.54, 0.90, 0.80, 0.74),
		18,
		22,
		16
	))
	_challenges_summary_label = Label.new()
	_challenges_summary_label.name = "ChallengesSummaryLabel"
	_challenges_summary_label.text = "COSMIC CHALLENGES  •  0 / 6 CLEARED"
	_challenges_summary_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_challenges_summary_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_challenges_summary_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_challenges_summary_label.add_theme_font_size_override("font_size", 25)
	_challenges_summary_label.add_theme_color_override("font_color", Color(0.88, 0.99, 0.95, 0.98))
	panel.add_child(_challenges_summary_label)
	return panel


func _sync_challenge_rows(target_count: int) -> void:
	while _challenge_rows.size() < target_count:
		var panel := PanelContainer.new()
		panel.name = "ChallengeCard%d" % _challenge_rows.size()
		panel.mouse_filter = Control.MOUSE_FILTER_PASS
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var style := UIStyle.make_glass_style(
			Color(0.105, 0.055, 0.205, 0.86),
			Color(0.48, 0.30, 0.66, 0.50),
			18,
			22,
			16
		)
		panel.add_theme_stylebox_override("panel", style)

		var hbox := HBoxContainer.new()
		hbox.mouse_filter = Control.MOUSE_FILTER_PASS
		hbox.add_theme_constant_override("separation", 16)
		panel.add_child(hbox)

		var left := VBoxContainer.new()
		left.mouse_filter = Control.MOUSE_FILTER_IGNORE
		left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		left.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		left.add_theme_constant_override("separation", 6)
		hbox.add_child(left)

		var top := HBoxContainer.new()
		top.mouse_filter = Control.MOUSE_FILTER_IGNORE
		top.add_theme_constant_override("separation", 10)
		left.add_child(top)

		var name_lbl := Label.new()
		name_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		name_lbl.add_theme_font_override("font", UIStyle.get_font_bold())
		name_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
		top.add_child(name_lbl)

		var reward_lbl := Label.new()
		reward_lbl.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		reward_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
		reward_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
		reward_lbl.add_theme_color_override("font_color", Color(0.56, 0.92, 0.82, 0.96))
		top.add_child(reward_lbl)

		var desc_lbl := Label.new()
		desc_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		desc_lbl.add_theme_font_override("font", UIStyle.get_font_regular())
		desc_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
		desc_lbl.add_theme_constant_override("line_spacing", 4)
		desc_lbl.add_theme_color_override("font_color", Color(0.84, 0.78, 0.94, 0.88))
		left.add_child(desc_lbl)

		var btn := Button.new()
		btn.name = "ChallengeActionButton"
		btn.mouse_filter = Control.MOUSE_FILTER_PASS
		btn.custom_minimum_size = Vector2(196, 90)
		btn.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		btn.focus_mode = Control.FOCUS_NONE
		btn.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
		btn.add_theme_font_override("font", UIStyle.get_font_semibold())
		btn.add_theme_font_size_override("font_size", 23)

		var norm_bg := Color(0.10, 0.22, 0.28, 0.95)
		var norm_bdr := Color(0.54, 0.90, 0.82, 0.90)
		var btn_norm := UIStyle.make_glass_style(norm_bg, norm_bdr, 14, 10, 8)
		var btn_norm_h := UIStyle.make_glass_style(norm_bg.lightened(0.08), norm_bdr.lightened(0.10), 14, 10, 8)
		var btn_norm_p := UIStyle.make_glass_style(norm_bg.darkened(0.08), norm_bdr, 14, 10, 8)

		var act_bg := Color(0.32, 0.13, 0.29, 0.95)
		var act_bdr := Color(0.96, 0.80, 0.52, 0.92)
		var btn_act := UIStyle.make_glass_style(act_bg, act_bdr, 14, 10, 8)
		var btn_act_h := UIStyle.make_glass_style(act_bg.lightened(0.08), act_bdr.lightened(0.10), 14, 10, 8)
		var btn_act_p := UIStyle.make_glass_style(act_bg.darkened(0.08), act_bdr, 14, 10, 8)

		var btn_done := UIStyle.make_glass_style(Color(0.11, 0.16, 0.24, 0.88), Color(0.56, 0.92, 0.82, 0.74), 14, 10, 8)
		btn.add_theme_stylebox_override("normal", btn_norm)
		btn.add_theme_stylebox_override("hover", btn_norm_h)
		btn.add_theme_stylebox_override("pressed", btn_norm_p)
		btn.add_theme_stylebox_override("disabled", btn_done)
		btn.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
		btn.add_theme_color_override("font_color", Color(0.95, 0.99, 0.98, 1.0))
		btn.add_theme_color_override("font_disabled_color", Color(0.76, 0.96, 0.88, 0.96))
		var row_idx := _challenge_rows.size()
		btn.pressed.connect(func() -> void: _on_challenge_row_pressed(row_idx))
		hbox.add_child(btn)

		_challenges_list.add_child(panel)
		_challenge_rows.append({
			"key": "",
			"active": false,
			"completed": false,
			"panel": panel,
			"style": style,
			"name_lbl": name_lbl,
			"reward_lbl": reward_lbl,
			"desc_lbl": desc_lbl,
			"btn": btn,
			"btn_norm": btn_norm,
			"btn_norm_h": btn_norm_h,
			"btn_norm_p": btn_norm_p,
			"btn_act": btn_act,
			"btn_act_h": btn_act_h,
			"btn_act_p": btn_act_p,
		})
	while _challenge_rows.size() > target_count:
		var removed: Dictionary = _challenge_rows.pop_back()
		(removed["panel"] as Control).queue_free()


func _on_challenge_row_pressed(row_idx: int) -> void:
	if row_idx >= 0 and row_idx < _challenge_rows.size():
		var row: Dictionary = _challenge_rows[row_idx]
		var btn: Button = row["btn"]
		if btn.disabled:
			return
		if bool(row.get("active", false)):
			challenge_exit_requested.emit()
		else:
			var key := String(row.get("key", ""))
			if not key.is_empty():
				challenge_start_requested.emit(key)


func _sync_milestone_rows(target_count: int) -> void:
	while _milestone_rows.size() < target_count:
		var panel := PanelContainer.new()
		panel.name = "MilestoneCard%d" % _milestone_rows.size()
		panel.mouse_filter = Control.MOUSE_FILTER_PASS
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var style := UIStyle.make_glass_style(
			Color(0.105, 0.055, 0.205, 0.86),
			Color(0.48, 0.30, 0.66, 0.50),
			18,
			22,
			16
		)
		panel.add_theme_stylebox_override("panel", style)

		var vbox := VBoxContainer.new()
		vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
		vbox.add_theme_constant_override("separation", 8)
		panel.add_child(vbox)

		var top_row := HBoxContainer.new()
		top_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		top_row.add_theme_constant_override("separation", 10)
		vbox.add_child(top_row)

		var name_lbl := Label.new()
		name_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		name_lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		name_lbl.add_theme_font_override("font", UIStyle.get_font_bold())
		name_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_SUBTITLE)
		top_row.add_child(name_lbl)

		var bonus_lbl := Label.new()
		bonus_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
		bonus_lbl.add_theme_font_size_override("font_size", 23)
		top_row.add_child(bonus_lbl)

		var desc_row := HBoxContainer.new()
		desc_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
		desc_row.add_theme_constant_override("separation", 12)
		vbox.add_child(desc_row)

		var desc_lbl := Label.new()
		desc_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		desc_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		desc_lbl.add_theme_font_override("font", UIStyle.get_font_regular())
		desc_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
		desc_lbl.add_theme_color_override("font_color", Color(0.84, 0.78, 0.94, 0.88))
		desc_row.add_child(desc_lbl)

		var prog_lbl := Label.new()
		prog_lbl.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		prog_lbl.add_theme_font_override("font", UIStyle.get_font_semibold())
		prog_lbl.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
		desc_row.add_child(prog_lbl)

		var bar := ProgressBar.new()
		bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
		bar.custom_minimum_size = Vector2(0, 10)
		bar.show_percentage = false
		bar.min_value = 0.0
		bar.max_value = 1.0
		var bar_bg := StyleBoxFlat.new()
		bar_bg.bg_color = Color(0.14, 0.075, 0.24, 0.90)
		bar_bg.set_corner_radius_all(5)
		var bar_fill := StyleBoxFlat.new()
		bar_fill.bg_color = Color(0.50, 0.88, 0.94, 0.90)
		bar_fill.set_corner_radius_all(5)
		bar.add_theme_stylebox_override("background", bar_bg)
		bar.add_theme_stylebox_override("fill", bar_fill)
		vbox.add_child(bar)

		_milestones_list.add_child(panel)
		_milestone_rows.append({
			"unlocked": false,
			"panel": panel,
			"style": style,
			"name_lbl": name_lbl,
			"bonus_lbl": bonus_lbl,
			"desc_lbl": desc_lbl,
			"prog_lbl": prog_lbl,
			"bar": bar,
			"bar_fill": bar_fill,
		})
	while _milestone_rows.size() > target_count:
		var removed: Dictionary = _milestone_rows.pop_back()
		var p := removed["panel"] as Control
		p.queue_free()


func set_upgrade_filter(filter_key: String) -> void:
	_ensure_ui()
	var norm := filter_key if filter_key in UPGRADE_FILTER_KEYS else "all"
	_upgrade_filter = norm
	_refresh_filter_styles()
	_apply_upgrade_filter()
	filter_changed.emit()


func get_upgrade_filter() -> String:
	_ensure_ui()
	return _upgrade_filter


func get_visible_card_count() -> int:
	_ensure_ui()
	var cnt := 0
	for card in _cards:
		if card.visible:
			cnt += 1
	return cnt


func set_lab_filter(filter_key: String) -> void:
	_ensure_ui()
	_lab_filter = "actionable" if filter_key == "actionable" else "all"
	_refresh_filter_styles()
	_apply_lab_filter()
	filter_changed.emit()


func get_lab_filter() -> String:
	_ensure_ui()
	return _lab_filter


func set_goals_filter(filter_key: String) -> void:
	_ensure_ui()
	_goals_filter = "actionable" if filter_key == "actionable" else "all"
	_refresh_filter_styles()
	_apply_goals_filter()
	filter_changed.emit()


func get_goals_filter() -> String:
	_ensure_ui()
	return _goals_filter


func _apply_pill_state(
	btn: Button,
	active: bool,
	act_n: StyleBoxFlat,
	act_h: StyleBoxFlat,
	act_p: StyleBoxFlat,
	inact_n: StyleBoxFlat,
	inact_h: StyleBoxFlat,
	inact_p: StyleBoxFlat,
	act_col: Color
) -> void:
	btn.add_theme_stylebox_override("normal", act_n if active else inact_n)
	btn.add_theme_stylebox_override("hover", act_h if active else inact_h)
	btn.add_theme_stylebox_override("pressed", act_p if active else inact_p)
	btn.add_theme_color_override("font_color", act_col if active else Color(0.78, 0.74, 0.90, 0.88))
	btn.add_theme_color_override("font_hover_color", act_col.lightened(0.05) if active else Color(0.92, 0.90, 0.98, 0.98))
	btn.add_theme_color_override("font_pressed_color", act_col.darkened(0.05) if active else Color(0.76, 0.72, 0.88, 0.90))


func _refresh_filter_styles() -> void:
	if not _ui_built:
		return
	var labels := {
		"all": "ALL",
		"affordable": ("AFFORD (%d)" % _last_affordable_count) if _last_affordable_count > 0 else "AFFORDABLE",
		"flight": "FLIGHT",
		"rockets": "ROCKETS",
		"idle": "IDLE",
	}
	for f_key_raw in UPGRADE_FILTER_KEYS:
		var f_key: String = String(f_key_raw)
		if not _filter_buttons.has(f_key):
			continue
		var btn: Button = _filter_buttons[f_key]
		var active: bool = (_upgrade_filter == f_key)
		btn.text = String(labels[f_key])
		_apply_pill_state(
			btn,
			active,
			_filter_active_style,
			_filter_active_hover,
			_filter_active_pressed,
			_filter_inactive_style,
			_filter_inactive_hover,
			_filter_inactive_pressed,
			Color(0.94, 0.99, 1.0, 1.0)
		)

	if _lab_filter_all_btn != null and _lab_filter_act_btn != null:
		var lab_all := (_lab_filter == "all")
		_apply_pill_state(
			_lab_filter_all_btn,
			lab_all,
			_pill_active_style,
			_pill_active_hover,
			_pill_active_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.94, 0.99, 1.0, 1.0)
		)
		_apply_pill_state(
			_lab_filter_act_btn,
			not lab_all,
			_pill_active_style,
			_pill_active_hover,
			_pill_active_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.94, 0.99, 1.0, 1.0)
		)

	if _goals_filter_all_btn != null and _goals_filter_act_btn != null:
		var goals_all := (_goals_filter == "all")
		_apply_pill_state(
			_goals_filter_all_btn,
			goals_all,
			_pill_active_style,
			_pill_active_hover,
			_pill_active_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.94, 0.99, 1.0, 1.0)
		)
		_apply_pill_state(
			_goals_filter_act_btn,
			not goals_all,
			_pill_active_style,
			_pill_active_hover,
			_pill_active_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.94, 0.99, 1.0, 1.0)
		)


func _matches_upgrade_filter(key: String, can_afford: bool) -> bool:
	match _upgrade_filter:
		"affordable":
			return can_afford
		"flight":
			return key in FILTER_FLIGHT_KEYS
		"rockets":
			return key in FILTER_ROCKETS_KEYS
		"idle":
			return key in FILTER_IDLE_KEYS
		_:
			return true


func _apply_upgrade_filter() -> void:
	if not _ui_built:
		return
	var visible_cnt := 0
	for i in range(_cards.size()):
		var card := _cards[i]
		var meta: Dictionary = _last_upgrades_meta[i] if i < _last_upgrades_meta.size() else {}
		var key := String(meta.get("key", card.get_upgrade_key()))
		var can_afford := bool(meta.get("can_afford", false))
		var show := _matches_upgrade_filter(key, can_afford)
		card.visible = show
		if show:
			visible_cnt += 1
	if _upgrades_empty_label != null:
		_upgrades_empty_label.visible = (visible_cnt == 0)
		if visible_cnt == 0:
			if _upgrade_filter == "affordable":
				_upgrades_empty_label.text = "No affordable upgrades yet — climb to earn Energy or switch to ALL"
			else:
				_upgrades_empty_label.text = "No upgrades match this filter — switch to ALL"


func _apply_lab_filter() -> void:
	if not _ui_built:
		return
	var visible_cnt := 0
	for row in _research_rows:
		var panel: Control = row["panel"]
		var status := String(row.get("status", "locked"))
		var show := (_lab_filter == "all") or (status != "completed")
		panel.visible = show
		if show:
			visible_cnt += 1
	if _lab_empty_label != null:
		_lab_empty_label.visible = (_research_rows.size() > 0 and visible_cnt == 0)


func _apply_goals_filter() -> void:
	if not _ui_built:
		return
	for row in _challenge_rows:
		var panel: Control = row["panel"]
		var is_done := bool(row.get("completed", false))
		var is_act := bool(row.get("active", false))
		panel.visible = (_goals_filter == "all") or is_act or (not is_done)
	for row in _milestone_rows:
		var panel: Control = row["panel"]
		var unlocked := bool(row.get("unlocked", false))
		panel.visible = (_goals_filter == "all") or (not unlocked)


func set_bulk_mode(mode: int) -> void:
	_ensure_ui()
	var norm := 0 if mode == 0 else (10 if mode == 10 else 1)
	if _bulk_mode != norm:
		_bulk_mode = norm
		_refresh_bulk_styles()
		bulk_mode_changed.emit(_bulk_mode)


func get_bulk_mode() -> int:
	return _bulk_mode


func _refresh_bulk_styles() -> void:
	if not _ui_built:
		return
	var entries := [
		[_bulk_btn_1, 1],
		[_bulk_btn_10, 10],
		[_bulk_btn_max, 0],
	]
	for e in entries:
		var btn: Button = e[0]
		var val: int = e[1]
		_apply_pill_state(
			btn,
			_bulk_mode == val,
			_pill_active_style,
			_pill_active_hover,
			_pill_active_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.94, 0.99, 1.0, 1.0)
		)

	_auto_buyer_button.visible = _auto_buyer_owned
	if _auto_buyer_owned:
		_auto_buyer_button.text = "AUTO-BUY: ON" if _auto_buyer_enabled else "AUTO-BUY: OFF"
		_apply_pill_state(
			_auto_buyer_button,
			_auto_buyer_enabled,
			_pill_auto_on_style,
			_pill_auto_on_hover,
			_pill_auto_on_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.99, 0.92, 0.68, 1.0)
		)

	_refresh_core_styles()
	_refresh_filter_styles()


func _refresh_core_styles() -> void:
	if not _ui_built:
		return
	var cores := [
		[_core_btn_pulse, "pulse", "+1 Charge • +25% Perfect Energy"],
		[_core_btn_harvester, "harvester", "+65% Drones • +35% Offline"],
		[_core_btn_slam, "slam", "+35% Rocket Thrust • +40% Slam"],
	]
	for entry in cores:
		var btn: Button = entry[0]
		var key: String = entry[1]
		var summary: String = entry[2]
		var active := (_active_core_key == key)
		_apply_pill_state(
			btn,
			active,
			_pill_core_active_style,
			_pill_core_active_hover,
			_pill_core_active_pressed,
			_pill_inactive_style,
			_pill_inactive_hover,
			_pill_inactive_pressed,
			Color(0.98, 0.92, 1.0, 1.0)
		)
		if active:
			_core_summary_label.text = summary


func _on_core_selected(core_key: String) -> void:
	if _active_core_key != core_key:
		_active_core_key = core_key
		_refresh_core_styles()
		flight_core_selected.emit(core_key)


func set_tab(tab_name: String) -> void:
	_ensure_ui()
	var normalized := tab_name if (tab_name == "lab" or tab_name == "prestige" or tab_name == "milestones") else "upgrades"
	_active_tab = normalized
	_upgrades_section.visible = (_active_tab == "upgrades")
	_lab_pane.visible = (_active_tab == "lab")
	_prestige_pane.visible = (_active_tab == "prestige")
	_milestones_pane.visible = (_active_tab == "milestones")
	_refresh_tab_styles()
	tab_changed.emit(_active_tab)


func get_active_tab() -> String:
	_ensure_ui()
	return _active_tab


func _refresh_tab_styles() -> void:
	if not _ui_built:
		return
	var is_up := (_active_tab == "upgrades")
	var is_lab := (_active_tab == "lab")
	var is_pr := (_active_tab == "prestige")
	var is_ms := (_active_tab == "milestones")

	_upgrades_tab_button.text = "UPGRADES ★" if _upgrades_highlight else "UPGRADES"
	var u_normal := _tab_upgrades_active if is_up else (_tab_upgrades_alert if _upgrades_highlight else _tab_inactive)
	_upgrades_tab_button.add_theme_stylebox_override("normal", u_normal)
	_upgrades_tab_button.add_theme_stylebox_override("hover", _tab_upgrades_hover)
	_upgrades_tab_button.add_theme_stylebox_override("pressed", _tab_upgrades_pressed)
	var u_col := Color(0.94, 0.99, 1.0, 1.0) if (is_up or _upgrades_highlight) else Color(0.78, 0.74, 0.90, 0.86)
	_upgrades_tab_button.add_theme_color_override("font_color", u_col)

	_lab_tab_button.text = "LAB ★" if _lab_highlight else "LAB"
	var l_normal := _tab_lab_active if is_lab else (_tab_lab_alert if _lab_highlight else _tab_inactive)
	_lab_tab_button.add_theme_stylebox_override("normal", l_normal)
	_lab_tab_button.add_theme_stylebox_override("hover", _tab_lab_hover)
	_lab_tab_button.add_theme_stylebox_override("pressed", _tab_lab_pressed)
	var l_col := Color(0.92, 1.0, 0.98, 1.0) if (is_lab or _lab_highlight) else Color(0.78, 0.74, 0.90, 0.86)
	_lab_tab_button.add_theme_color_override("font_color", l_col)

	_prestige_tab_button.text = "PRESTIGE ★" if _prestige_highlight else "PRESTIGE"
	var p_normal := _tab_prestige_active if is_pr else (_tab_prestige_alert if _prestige_highlight else _tab_inactive)
	_prestige_tab_button.add_theme_stylebox_override("normal", p_normal)
	_prestige_tab_button.add_theme_stylebox_override("hover", _tab_prestige_hover)
	_prestige_tab_button.add_theme_stylebox_override("pressed", _tab_prestige_pressed)
	var p_col := Color(0.99, 0.91, 0.68, 1.0) if (is_pr or _prestige_highlight) else Color(0.78, 0.74, 0.90, 0.86)
	_prestige_tab_button.add_theme_color_override("font_color", p_col)

	_milestones_tab_button.text = "GOALS ★" if _goals_highlight else "GOALS"
	var g_normal := _tab_milestones_active if is_ms else (_tab_goals_alert if _goals_highlight else _tab_inactive)
	_milestones_tab_button.add_theme_stylebox_override("normal", g_normal)
	_milestones_tab_button.add_theme_stylebox_override("hover", _tab_milestones_hover)
	_milestones_tab_button.add_theme_stylebox_override("pressed", _tab_milestones_pressed)
	var g_col := Color(0.96, 0.92, 1.0, 1.0) if (is_ms or _goals_highlight) else Color(0.78, 0.74, 0.90, 0.86)
	_milestones_tab_button.add_theme_color_override("font_color", g_col)


func open_store() -> void:
	_ensure_ui()
	if not visible:
		visible = true


func close_store() -> void:
	_ensure_ui()
	if visible:
		visible = false
		closed.emit()


func is_open() -> bool:
	return visible


func update_store(
	hud: Dictionary,
	upgrades: Array,
	prestige_upgrades: Array = [],
	milestones: Array = [],
	research_projects: Array = [],
	void_relics: Array = [],
	challenges: Array = [],
	daily_status: Dictionary = {},
	bounties: Array = [],
	constellations: Array = []
) -> void:
	_ensure_ui()
	var energy_text := String(hud.get("energy_formatted", "0"))
	_energy_pill_label.text = "%s ⚡" % energy_text

	_auto_buyer_owned = bool(hud.get("auto_buyer_owned", false))
	_auto_buyer_enabled = bool(hud.get("auto_buyer_enabled", false))
	_active_core_key = String(hud.get("active_core_key", "pulse"))
	_refresh_bulk_styles()

	_sync_card_count(upgrades.size())
	_last_upgrades_meta.clear()
	var affordable_in_view := 0
	for i in range(upgrades.size()):
		var u: Dictionary = upgrades[i]
		_cards[i].update_data(u, _bulk_mode)
		var can_aff := bool(u.get("can_afford", false)) and not bool(u.get("is_maxed", false))
		if can_aff:
			affordable_in_view += 1
		_last_upgrades_meta.append({
			"key": String(u.get("key", "")),
			"can_afford": can_aff,
		})
	_last_affordable_count = affordable_in_view
	_refresh_filter_styles()
	_apply_upgrade_filter()

	var affordable_upgrades := int(hud.get("affordable_count", affordable_in_view))
	var can_prestige := bool(hud.get("can_prestige", false))
	var can_fold := bool(hud.get("can_cosmic_fold", false))
	var affordable_prestige := int(hud.get("affordable_prestige_count", 0))
	var affordable_constellations := int(hud.get("affordable_constellation_count", 0))
	var affordable_void_relics := int(hud.get("affordable_void_relic_count", 0))
	var affordable_research := int(hud.get("affordable_research_count", 0))
	var can_claim_daily := bool(daily_status.get("can_claim", hud.get("can_claim_daily_reward", false)))
	var claimable_bounties := int(hud.get("claimable_bounty_count", 0))
	var can_build_beacon := bool(hud.get("can_build_astral_beacon", false))
	_upgrades_highlight = affordable_upgrades > 0
	_lab_highlight = affordable_research > 0 or can_claim_daily
	_prestige_highlight = can_prestige or can_fold or affordable_prestige > 0 or affordable_constellations > 0 or affordable_void_relics > 0
	_goals_highlight = can_build_beacon or claimable_bounties > 0
	_refresh_tab_styles()

	var shards_fmt := String(hud.get("starlight_shards_formatted", "0"))
	_shards_pill_label.text = "★ %s" % shards_fmt

	var run_peak_fmt := String(hud.get("run_best_altitude_formatted", "0.0m"))
	var min_alt := float(hud.get("prestige_min_altitude", 2500.0))
	var min_alt_fmt := ("%.1fkm" % (min_alt / 1000.0)) if min_alt >= 1000.0 else ("%dm" % int(round(min_alt)))
	var pending_fmt := String(hud.get("pending_prestige_shards_formatted", "0"))

	if can_prestige:
		_prestige_status_label.text = "Shift now for +%s ★ Starlight Shards" % pending_fmt
		_prestige_status_label.add_theme_color_override("font_color", Color(0.98, 0.85, 0.54, 0.98))
		_prestige_button.text = "HORIZON SHIFT  (+%s ★)" % pending_fmt
		_prestige_button.disabled = false
		_prestige_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	else:
		_prestige_status_label.text = "Run Peak: %s / %s" % [run_peak_fmt, min_alt_fmt]
		_prestige_status_label.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.96))
		_prestige_button.text = "REACH %s TO SHIFT" % min_alt_fmt
		_prestige_button.disabled = true
		_prestige_button.mouse_default_cursor_shape = Control.CURSOR_ARROW

	if not prestige_upgrades.is_empty():
		_sync_prestige_card_count(prestige_upgrades.size())
		for i in range(prestige_upgrades.size()):
			var raw: Dictionary = prestige_upgrades[i]
			var card_data := raw.duplicate()
			if not bool(raw.get("is_maxed", false)):
				card_data["cost_formatted"] = "%s ★" % String(raw.get("cost_formatted", "0"))
			card_data["is_unlock"] = false
			card_data["bulk_count"] = 1
			_prestige_cards[i].update_data(card_data)

	# Starlight Constellations section (between Starlight Prestige Upgrades and Cosmic Fold)
	var c_unlocked := int(hud.get("unlocked_constellation_count", 0))
	var c_total := int(hud.get("total_constellation_count", 6))
	_constellations_summary_label.text = "✦ STARLIGHT CONSTELLATIONS  (%d / %d)" % [c_unlocked, c_total]
	if not constellations.is_empty():
		_sync_constellation_rows(constellations.size())
		for i in range(constellations.size()):
			var c: Dictionary = constellations[i]
			var row: Dictionary = _constellation_rows[i]
			var unlocked := bool(c.get("unlocked", false))
			var can_afford := bool(c.get("can_afford", false))
			row["key"] = String(c.get("key", ""))
			var style: StyleBoxFlat = row["style"]
			var name_lbl: Label = row["name_lbl"]
			var desc_lbl: Label = row["desc_lbl"]
			var btn: Button = row["btn"]
			name_lbl.text = "%s%s  •  %s" % [
				"✦ " if unlocked else "",
				String(c.get("name", "")),
				String(c.get("subtitle", "")),
			]
			desc_lbl.text = String(c.get("description", ""))
			if unlocked:
				style.bg_color = Color(0.14, 0.11, 0.28, 0.94)
				style.border_color = Color(0.56, 0.90, 0.96, 0.86)
				name_lbl.add_theme_color_override("font_color", Color(0.88, 0.98, 1.0, 1.0))
				btn.text = "ACTIVE ✦"
				btn.disabled = true
				btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
			else:
				style.bg_color = Color(0.115, 0.065, 0.23, 0.88) if can_afford else Color(0.095, 0.05, 0.195, 0.82)
				style.border_color = Color(0.96, 0.82, 0.52, 0.84) if can_afford else Color(0.48, 0.32, 0.66, 0.48)
				name_lbl.add_theme_color_override("font_color", Color(0.98, 0.90, 0.66, 1.0) if can_afford else Color(0.90, 0.86, 0.98, 0.92))
				btn.text = "UNLOCK\n%s" % String(c.get("cost_formatted", "0 ★"))
				btn.disabled = not can_afford
				btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if can_afford else Control.CURSOR_ARROW

	# Cosmic Fold & Void Relics section
	_prisms_pill_label.text = "◈ %s" % String(hud.get("void_prisms_formatted", "0"))
	var fold_alt_fmt := String(hud.get("fold_best_altitude_formatted", hud.get("best_altitude_formatted", "0.0m")))
	var pending_prisms_fmt := String(hud.get("pending_void_prisms_formatted", "0"))
	if can_fold:
		_cosmic_fold_status_label.text = "Fold now for +%s ◈ Void Prisms (Folds: %d)" % [pending_prisms_fmt, int(hud.get("cosmic_fold_count", 0))]
		_cosmic_fold_status_label.add_theme_color_override("font_color", Color(0.86, 0.78, 1.0, 0.98))
		_cosmic_fold_button.text = "COSMIC FOLD  (+%s ◈)" % pending_prisms_fmt
		_cosmic_fold_button.disabled = false
		_cosmic_fold_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	else:
		_cosmic_fold_status_label.text = "Cycle Peak: %s / 1.00Mm" % fold_alt_fmt
		_cosmic_fold_status_label.add_theme_color_override("font_color", Color(0.56, 0.90, 0.96, 0.94))
		_cosmic_fold_button.text = "REACH 1.00Mm TO FOLD"
		_cosmic_fold_button.disabled = true
		_cosmic_fold_button.mouse_default_cursor_shape = Control.CURSOR_ARROW

	if not void_relics.is_empty():
		_sync_void_relic_card_count(void_relics.size())
		for i in range(void_relics.size()):
			var raw_v: Dictionary = void_relics[i]
			var v_data := raw_v.duplicate()
			v_data["is_unlock"] = false
			v_data["bulk_count"] = 1
			_void_relic_cards[i].update_data(v_data)

	# Cosmic Bounties section (top of GOALS tab)
	var b_done_total := int(hud.get("bounties_completed_total", 0))
	var b_mastery_pct := int(hud.get("bounty_mastery_bonus_pct", 0))
	_bounties_summary_label.text = "COSMIC BOUNTIES  •  DONE: %d  •  MASTERY +%d%%" % [b_done_total, b_mastery_pct]
	if not bounties.is_empty():
		_sync_bounty_rows(bounties.size())
		for i in range(bounties.size()):
			var b: Dictionary = bounties[i]
			var row: Dictionary = _bounty_rows[i]
			var is_done := bool(b.get("is_complete", false))
			var style: StyleBoxFlat = row["style"]
			var title_lbl: Label = row["title_lbl"]
			var prog_lbl: Label = row["prog_lbl"]
			var bar: ProgressBar = row["bar"]
			var bar_fill: StyleBoxFlat = row["bar_fill"]
			var btn: Button = row["btn"]
			title_lbl.text = ("★ " if is_done else "") + String(b.get("title", ""))
			prog_lbl.text = String(b.get("progress_label", ""))
			bar.value = clampf(float(b.get("progress_frac", 0.0)), 0.0, 1.0)
			if is_done:
				style.bg_color = Color(0.16, 0.10, 0.26, 0.94)
				style.border_color = Color(0.97, 0.84, 0.54, 0.90)
				title_lbl.add_theme_color_override("font_color", Color(0.99, 0.90, 0.62, 1.0))
				bar_fill.bg_color = Color(0.97, 0.84, 0.54, 0.94)
				btn.text = "CLAIM ★\n%s" % String(b.get("reward_preview", ""))
				btn.disabled = false
				btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
			else:
				style.bg_color = Color(0.105, 0.055, 0.205, 0.86)
				style.border_color = Color(0.48, 0.32, 0.66, 0.48)
				title_lbl.add_theme_color_override("font_color", Color(0.92, 0.90, 1.0, 0.94))
				bar_fill.bg_color = Color(0.50, 0.90, 0.94, 0.90)
				btn.text = String(b.get("reward_preview", ""))
				btn.disabled = true
				btn.mouse_default_cursor_shape = Control.CURSOR_ARROW

	# 5-Stage Astral Beacon card
	var b_stage := int(hud.get("astral_beacon_stage", 0))
	var b_max := int(hud.get("astral_beacon_max_stage", 5))
	var b_name := String(hud.get("astral_beacon_stage_name", "Unbuilt"))
	var b_cost_fmt := String(hud.get("astral_beacon_next_cost_formatted", ""))
	var b_can := bool(hud.get("can_build_astral_beacon", false))
	var b_done := bool(hud.get("astral_beacon_complete", false))
	_beacon_stage_label.text = "%d / %d  •  %s" % [b_stage, b_max, b_name.to_upper()]
	_beacon_progress_bar.max_value = float(b_max)
	_beacon_progress_bar.value = float(b_stage)
	if b_done:
		_beacon_desc_label.text = "★ ASTRAL BEACON COMPLETE! All 5 stages illuminated (+250% Energy). Endless Ascent awaits."
		_beacon_button.text = "★ BEACON ILLUMINATED ★"
		_beacon_button.disabled = true
		_beacon_button.mouse_default_cursor_shape = Control.CURSOR_ARROW
	else:
		var stage5_note := " (Requires 10.00Gm Best Alt!)" if b_stage == b_max - 1 else ""
		_beacon_desc_label.text = "Construct all 5 stages (+50%% Energy per stage) to complete Cosmic Pulse.%s" % stage5_note
		_beacon_button.text = "BUILD STAGE %d  (%s)" % [b_stage + 1, b_cost_fmt]
		_beacon_button.disabled = not b_can
		_beacon_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if b_can else Control.CURSOR_ARROW

	# 6 Cosmic Challenges section
	var ch_done := int(hud.get("completed_challenge_count", 0))
	var ch_tot := int(hud.get("total_challenge_count", 6))
	var active_ch_name := String(hud.get("active_challenge_name", ""))
	if not active_ch_name.is_empty():
		_challenges_summary_label.text = "ACTIVE: %s (GOAL %s)  •  %d / %d CLEARED" % [
			active_ch_name.to_upper(),
			String(hud.get("active_challenge_target_formatted", "")),
			ch_done,
			ch_tot
		]
	else:
		_challenges_summary_label.text = "COSMIC CHALLENGES  •  %d / %d CLEARED" % [ch_done, ch_tot]

	if not challenges.is_empty():
		_sync_challenge_rows(challenges.size())
		for i in range(challenges.size()):
			var c: Dictionary = challenges[i]
			var row: Dictionary = _challenge_rows[i]
			var is_done := bool(c.get("completed", false))
			var is_act := bool(c.get("active", false))
			row["key"] = String(c.get("key", ""))
			row["active"] = is_act
			row["completed"] = is_done
			var style: StyleBoxFlat = row["style"]
			var name_lbl: Label = row["name_lbl"]
			var reward_lbl: Label = row["reward_lbl"]
			var desc_lbl: Label = row["desc_lbl"]
			var btn: Button = row["btn"]
			var btn_norm: StyleBoxFlat = row["btn_norm"]
			var btn_norm_h: StyleBoxFlat = row["btn_norm_h"]
			var btn_norm_p: StyleBoxFlat = row["btn_norm_p"]
			var btn_act: StyleBoxFlat = row["btn_act"]
			var btn_act_h: StyleBoxFlat = row["btn_act_h"]
			var btn_act_p: StyleBoxFlat = row["btn_act_p"]

			name_lbl.text = ("★ " if is_done else "") + String(c.get("name", ""))
			reward_lbl.text = String(c.get("reward_label", ""))
			desc_lbl.text = String(c.get("description", ""))
			if is_act:
				btn.text = "EXIT\nTRIAL"
				btn.disabled = false
				btn.add_theme_stylebox_override("normal", btn_act)
				btn.add_theme_stylebox_override("hover", btn_act_h)
				btn.add_theme_stylebox_override("pressed", btn_act_p)
				btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
				style.bg_color = Color(0.20, 0.10, 0.26, 0.94)
				style.border_color = Color(0.96, 0.80, 0.52, 0.90)
				name_lbl.add_theme_color_override("font_color", Color(0.98, 0.88, 0.60, 1.0))
			elif is_done:
				btn.text = "DONE ★"
				btn.disabled = true
				btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
				style.bg_color = Color(0.11, 0.14, 0.24, 0.90)
				style.border_color = Color(0.56, 0.92, 0.82, 0.78)
				name_lbl.add_theme_color_override("font_color", Color(0.76, 0.98, 0.88, 1.0))
			else:
				btn.text = "START\n%s" % String(c.get("target_formatted", ""))
				btn.disabled = false
				btn.add_theme_stylebox_override("normal", btn_norm)
				btn.add_theme_stylebox_override("hover", btn_norm_h)
				btn.add_theme_stylebox_override("pressed", btn_norm_p)
				btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
				style.bg_color = Color(0.105, 0.055, 0.205, 0.86)
				style.border_color = Color(0.48, 0.30, 0.66, 0.50)
				name_lbl.add_theme_color_override("font_color", Color(0.93, 0.90, 1.0, 0.96))

	var unlocked_cnt := int(hud.get("unlocked_milestone_count", 0))
	var total_cnt := int(hud.get("total_milestone_count", 10))
	var m_mult := float(hud.get("milestone_multiplier", 1.0))
	_milestone_summary_label.text = "MILESTONES %d / %d  •  PERMANENT BONUS: %.2fx ENERGY" % [unlocked_cnt, total_cnt, m_mult]

	if not milestones.is_empty():
		_sync_milestone_rows(milestones.size())
		for i in range(milestones.size()):
			var m: Dictionary = milestones[i]
			var row: Dictionary = _milestone_rows[i]
			var unlocked := bool(m.get("unlocked", false))
			row["unlocked"] = unlocked
			var style: StyleBoxFlat = row["style"]
			var name_lbl: Label = row["name_lbl"]
			var bonus_lbl: Label = row["bonus_lbl"]
			var desc_lbl: Label = row["desc_lbl"]
			var prog_lbl: Label = row["prog_lbl"]
			var bar: ProgressBar = row["bar"]
			var bar_fill: StyleBoxFlat = row["bar_fill"]

			name_lbl.text = ("★ " if unlocked else "") + String(m.get("name", ""))
			bonus_lbl.text = String(m.get("bonus_label", ""))
			desc_lbl.text = String(m.get("description", ""))
			prog_lbl.text = String(m.get("progress_label", ""))
			bar.value = clampf(float(m.get("progress_frac", 0.0)), 0.0, 1.0)

			if unlocked:
				style.bg_color = Color(0.14, 0.095, 0.25, 0.92)
				style.border_color = Color(0.96, 0.80, 0.52, 0.80)
				name_lbl.add_theme_color_override("font_color", Color(0.98, 0.88, 0.62, 1.0))
				bonus_lbl.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 1.0))
				prog_lbl.add_theme_color_override("font_color", Color(0.96, 0.80, 0.52, 0.96))
				bar_fill.bg_color = Color(0.96, 0.80, 0.52, 0.92)
			else:
				style.bg_color = Color(0.105, 0.055, 0.205, 0.84)
				style.border_color = Color(0.48, 0.30, 0.66, 0.48)
				name_lbl.add_theme_color_override("font_color", Color(0.91, 0.87, 0.98, 0.94))
				bonus_lbl.add_theme_color_override("font_color", Color(0.78, 0.70, 0.94, 0.88))
				prog_lbl.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.88))
				bar_fill.bg_color = Color(0.50, 0.88, 0.94, 0.88)
	_apply_goals_filter()

	# Daily Resonance Check-In Streak card (top of LAB tab)
	if not daily_status.is_empty():
		var d_streak := int(daily_status.get("streak_day", 0))
		var d_next := clampi(int(daily_status.get("next_day", 1)), 1, 7)
		var d_can := bool(daily_status.get("can_claim", false))
		var d_next_fmt := String(daily_status.get("next_formatted", ""))
		var d_stacks := int(daily_status.get("mastery_stacks", 0))
		var d_max_stacks := int(daily_status.get("max_mastery_stacks", 10))
		var d_bonus_pct := int(daily_status.get("mastery_bonus_pct", 0))
		var d_preview := String(daily_status.get("next_reward_preview", ""))
		var effective_streak := 7 if (d_streak == 0 and not d_can and d_stacks > 0) else d_streak
		if d_streak == 0 and not d_can and d_stacks > 0:
			_daily_title_label.text = "★ DAILY RESONANCE (DAY 7!)"
		else:
			var display_day := d_next if d_can else maxi(d_streak, 1)
			_daily_title_label.text = "★ DAILY RESONANCE (DAY %d/7)" % display_day
		_daily_mastery_label.text = "MASTERY +%d%% (%d/%d)" % [d_bonus_pct, d_stacks, d_max_stacks]
		_daily_preview_label.text = ("Today's Gift: " if d_can else "Next Gift: ") + d_preview
		for i in range(mini(7, _daily_pip_styles.size())):
			var day_num := i + 1
			var p_style: StyleBoxFlat = _daily_pip_styles[i]
			var p_lbl: Label = _daily_pip_labels[i]
			if day_num <= effective_streak:
				p_style.bg_color = Color(0.28, 0.16, 0.25, 0.94)
				p_style.border_color = Color(0.96, 0.80, 0.52, 0.90)
				p_lbl.text = "★%d" % day_num
				p_lbl.add_theme_color_override("font_color", Color(0.99, 0.90, 0.64, 1.0))
			elif d_can and day_num == d_next:
				p_style.bg_color = Color(0.10, 0.24, 0.31, 0.96)
				p_style.border_color = Color(0.52, 0.90, 0.95, 0.96)
				p_lbl.text = "D%d" % day_num
				p_lbl.add_theme_color_override("font_color", Color(0.95, 0.99, 1.0, 1.0))
			else:
				p_style.bg_color = Color(0.10, 0.055, 0.195, 0.82)
				p_style.border_color = Color(0.48, 0.32, 0.66, 0.44)
				p_lbl.text = "D%d" % day_num
				p_lbl.add_theme_color_override("font_color", Color(0.78, 0.72, 0.90, 0.80))
		if d_can:
			_daily_claim_button.text = "CLAIM DAY %d GIFT ★" % d_next
			_daily_claim_button.disabled = false
			_daily_claim_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		else:
			_daily_claim_button.text = "CLAIMED • NEXT IN %s" % d_next_fmt
			_daily_claim_button.disabled = true
			_daily_claim_button.mouse_default_cursor_shape = Control.CURSOR_ARROW

	var active_res := int(hud.get("active_research_count", 0))
	var max_slots := int(hud.get("max_research_slots", 1))
	var done_res := int(hud.get("completed_research_count", 0))
	var total_res := int(hud.get("total_research_count", 10))
	_lab_summary_label.text = "RESEARCH LAB  •  SLOTS %d / %d  •  %d / %d DONE" % [active_res, max_slots, done_res, total_res]

	var od_rem := float(hud.get("overdrive_remaining_secs", 0.0))
	if od_rem >= 28740.0:
		_overdrive_button.text = "⚡ OVERDRIVE +50% MAXED (8h 00m)"
		_overdrive_button.disabled = true
		_overdrive_button.mouse_default_cursor_shape = Control.CURSOR_ARROW
	elif bool(hud.get("overdrive_active", false)):
		_overdrive_button.text = "⚡ OVERDRIVE +50%% ACTIVE (%s)  •  +2h" % String(hud.get("overdrive_formatted", ""))
		_overdrive_button.disabled = false
		_overdrive_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	else:
		_overdrive_button.text = "⚡ ACTIVATE +2h OVERDRIVE (+50% ENERGY)"
		_overdrive_button.disabled = false
		_overdrive_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND

	if not research_projects.is_empty():
		_sync_research_rows(research_projects.size())
		for i in range(research_projects.size()):
			var r: Dictionary = research_projects[i]
			var row: Dictionary = _research_rows[i]
			row["key"] = String(r.get("key", ""))
			var status := String(r.get("status", "locked"))
			row["status"] = status
			var style: StyleBoxFlat = row["style"]
			var name_lbl: Label = row["name_lbl"]
			var time_lbl: Label = row["time_lbl"]
			var desc_lbl: Label = row["desc_lbl"]
			var bar: ProgressBar = row["bar"]
			var bar_fill: StyleBoxFlat = row["bar_fill"]
			var btn: Button = row["btn"]

			name_lbl.text = ("★ " if status == "completed" else "") + String(r.get("name", ""))
			desc_lbl.text = String(r.get("description", ""))
			bar.value = clampf(float(r.get("progress_frac", 0.0)), 0.0, 1.0)

			if status == "completed":
				time_lbl.text = "COMPLETE"
				btn.text = "DONE"
				btn.disabled = true
				btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
				style.bg_color = Color(0.125, 0.10, 0.245, 0.90)
				style.border_color = Color(0.96, 0.80, 0.52, 0.78)
				name_lbl.add_theme_color_override("font_color", Color(0.98, 0.88, 0.62, 1.0))
				bar_fill.bg_color = Color(0.96, 0.80, 0.52, 0.92)
			elif status == "in_progress":
				time_lbl.text = "LEFT: %s" % String(r.get("remaining_formatted", ""))
				btn.text = "ACTIVE"
				btn.disabled = true
				btn.mouse_default_cursor_shape = Control.CURSOR_ARROW
				style.bg_color = Color(0.09, 0.17, 0.25, 0.94)
				style.border_color = Color(0.50, 0.90, 0.86, 0.88)
				name_lbl.add_theme_color_override("font_color", Color(0.88, 0.99, 0.98, 1.0))
				bar_fill.bg_color = Color(0.50, 0.90, 0.86, 0.92)
			else:
				time_lbl.text = String(r.get("duration_formatted", ""))
				btn.text = "START\n%s ⚡" % String(r.get("cost_formatted", "0"))
				btn.disabled = not bool(r.get("can_start", false))
				btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if not btn.disabled else Control.CURSOR_ARROW
				style.bg_color = Color(0.115, 0.065, 0.225, 0.88) if not btn.disabled else Color(0.10, 0.055, 0.195, 0.80)
				style.border_color = Color(0.50, 0.90, 0.86, 0.74) if not btn.disabled else Color(0.48, 0.30, 0.66, 0.46)
				name_lbl.add_theme_color_override("font_color", Color(0.94, 0.92, 1.0, 0.96))
				bar_fill.bg_color = Color(0.50, 0.88, 0.94, 0.88)
	_apply_lab_filter()


func get_cards() -> Array[UpgradeCard]:
	_ensure_ui()
	return _cards


func get_prestige_cards() -> Array[UpgradeCard]:
	_ensure_ui()
	return _prestige_cards


func get_void_relic_cards() -> Array[UpgradeCard]:
	_ensure_ui()
	return _void_relic_cards


func get_challenge_count() -> int:
	_ensure_ui()
	return _challenge_rows.size()


func get_challenge_button(idx: int) -> Button:
	_ensure_ui()
	if idx >= 0 and idx < _challenge_rows.size():
		return _challenge_rows[idx]["btn"] as Button
	return null


func get_cosmic_fold_button() -> Button:
	_ensure_ui()
	return _cosmic_fold_button


func get_beacon_button() -> Button:
	_ensure_ui()
	return _beacon_button


func get_milestone_count() -> int:
	_ensure_ui()
	return _milestone_rows.size()


func get_research_count() -> int:
	_ensure_ui()
	return _research_rows.size()


func get_prestige_button() -> Button:
	_ensure_ui()
	return _prestige_button


func get_daily_claim_button() -> Button:
	_ensure_ui()
	return _daily_claim_button


func get_bounty_count() -> int:
	_ensure_ui()
	return _bounty_rows.size()


func get_constellation_count() -> int:
	_ensure_ui()
	return _constellation_rows.size()


func _on_card_purchase_requested(key: String) -> void:
	upgrade_selected.emit(key, _bulk_mode)


func _on_prestige_card_purchase_requested(key: String) -> void:
	prestige_upgrade_selected.emit(key)


func _on_void_relic_purchase_requested(key: String) -> void:
	void_relic_selected.emit(key)


func _on_prestige_button_pressed() -> void:
	if not _prestige_button.disabled:
		prestige_requested.emit()


func _on_auto_buyer_pressed() -> void:
	if _auto_buyer_owned:
		_auto_buyer_enabled = not _auto_buyer_enabled
		_refresh_bulk_styles()
		auto_buyer_toggled.emit(_auto_buyer_enabled)


func _on_backdrop_gui_input(event: InputEvent) -> void:
	if not visible or event.device == -1:
		return

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_LEFT and mb.pressed:
			close_store()
			_backdrop.accept_event()
	elif event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		if st.pressed:
			close_store()
			_backdrop.accept_event()


func _unhandled_input(event: InputEvent) -> void:
	if visible and event.is_action_pressed("ui_cancel"):
		close_store()
		get_viewport().set_input_as_handled()

class_name StoreWindow
extends Control

signal upgrade_selected(key: String)
signal prestige_requested()
signal prestige_upgrade_selected(key: String)
signal closed()

var _ui_built: bool = false
var _active_tab: String = "upgrades"
var _prestige_highlight: bool = false

var _backdrop: ColorRect
var _modal_panel: PanelContainer
var _energy_pill_label: Label
var _close_button: Button

var _upgrades_tab_button: Button
var _prestige_tab_button: Button
var _tab_upgrades_active: StyleBoxFlat
var _tab_prestige_active: StyleBoxFlat
var _tab_inactive: StyleBoxFlat
var _tab_prestige_alert: StyleBoxFlat

var _upgrades_pane: ScrollContainer
var _card_list: VBoxContainer
var _cards: Array[UpgradeCard] = []

var _prestige_pane: ScrollContainer
var _prestige_vbox: VBoxContainer
var _shards_pill_label: Label
var _prestige_status_label: Label
var _prestige_button: Button
var _prestige_btn_ready: StyleBoxFlat
var _prestige_btn_hover: StyleBoxFlat
var _prestige_btn_pressed: StyleBoxFlat
var _prestige_btn_disabled: StyleBoxFlat
var _prestige_cards: Array[UpgradeCard] = []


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

	# Semi-transparent dark backdrop; clicking outside modal closes the store
	_backdrop = ColorRect.new()
	_backdrop.name = "StoreBackdrop"
	_backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_backdrop.color = Color(0.04, 0.01, 0.10, 0.78)
	_backdrop.mouse_filter = Control.MOUSE_FILTER_STOP
	_backdrop.gui_input.connect(_on_backdrop_gui_input)
	add_child(_backdrop)

	# Centered frosted-glass modal (~90% width, ~78% height)
	_modal_panel = PanelContainer.new()
	_modal_panel.name = "StoreModalPanel"
	_modal_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_modal_panel.anchor_left = 0.05
	_modal_panel.anchor_right = 0.95
	_modal_panel.anchor_top = 0.11
	_modal_panel.anchor_bottom = 0.89
	_modal_panel.offset_left = 0.0
	_modal_panel.offset_right = 0.0
	_modal_panel.offset_top = 0.0
	_modal_panel.offset_bottom = 0.0
	_modal_panel.custom_minimum_size = Vector2(460, 560)

	var panel_style := _make_box_style(
		Color(0.085, 0.045, 0.17, 0.94),
		Color(0.86, 0.44, 0.72, 0.50),
		28,
		26,
		24
	)
	panel_style.shadow_color = Color(0.02, 0.0, 0.08, 0.65)
	panel_style.shadow_size = 24
	_modal_panel.add_theme_stylebox_override("panel", panel_style)
	add_child(_modal_panel)

	var root_vbox := VBoxContainer.new()
	root_vbox.add_theme_constant_override("separation", 16)
	_modal_panel.add_child(root_vbox)

	# Header bar: Title + Live Energy pill + Close button
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 14)
	root_vbox.add_child(header)

	var title := Label.new()
	title.text = "C O S M I C   S T O R E"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.add_theme_font_size_override("font_size", 28)
	title.add_theme_color_override("font_color", Color(0.98, 0.92, 1.0, 1.0))
	title.add_theme_color_override("font_shadow_color", Color(1.0, 0.18, 0.62, 0.45))
	title.add_theme_constant_override("shadow_offset_y", 2)
	header.add_child(title)

	var energy_pill := PanelContainer.new()
	energy_pill.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	energy_pill.add_theme_stylebox_override("panel", _make_box_style(
		Color(0.08, 0.17, 0.27, 0.92),
		Color(0.46, 0.86, 0.92, 0.72),
		14,
		16,
		8
	))
	header.add_child(energy_pill)

	_energy_pill_label = Label.new()
	_energy_pill_label.name = "StoreEnergyLabel"
	_energy_pill_label.text = "0 ⚡"
	_energy_pill_label.add_theme_font_size_override("font_size", 22)
	_energy_pill_label.add_theme_color_override("font_color", Color(0.28, 0.97, 1.0, 1.0))
	energy_pill.add_child(_energy_pill_label)

	_close_button = Button.new()
	_close_button.name = "CloseStoreButton"
	_close_button.text = "✕"
	_close_button.custom_minimum_size = Vector2(54, 54)
	_close_button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_close_button.focus_mode = Control.FOCUS_NONE
	_close_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_close_button.add_theme_font_size_override("font_size", 24)
	_close_button.add_theme_color_override("font_color", Color(1.0, 0.88, 0.96, 1.0))
	_close_button.add_theme_stylebox_override("normal", _make_box_style(Color(0.14, 0.05, 0.24, 0.90), Color(1.0, 0.26, 0.66, 0.72), 14, 0, 0))
	_close_button.add_theme_stylebox_override("hover", _make_box_style(Color(0.26, 0.08, 0.38, 0.96), Color(1.0, 0.42, 0.78, 0.95), 14, 0, 0))
	_close_button.add_theme_stylebox_override("pressed", _make_box_style(Color(0.10, 0.03, 0.18, 0.98), Color(1.0, 0.26, 0.66, 0.85), 14, 0, 0))
	_close_button.pressed.connect(close_store)
	header.add_child(_close_button)

	# 2-tab bar directly below the Store header: UPGRADES | PRESTIGE
	var tab_bar := HBoxContainer.new()
	tab_bar.name = "StoreTabBar"
	tab_bar.add_theme_constant_override("separation", 12)
	root_vbox.add_child(tab_bar)

	_tab_upgrades_active = _make_box_style(Color(0.10, 0.22, 0.34, 0.94), Color(0.46, 0.88, 0.94, 0.88), 14, 16, 10)
	_tab_prestige_active = _make_box_style(Color(0.24, 0.11, 0.28, 0.94), Color(0.96, 0.78, 0.50, 0.92), 14, 16, 10)
	_tab_inactive = _make_box_style(Color(0.09, 0.04, 0.18, 0.76), Color(0.56, 0.36, 0.74, 0.42), 14, 16, 10)
	_tab_prestige_alert = _make_box_style(Color(0.18, 0.09, 0.24, 0.90), Color(0.96, 0.78, 0.50, 0.88), 14, 16, 10)

	_upgrades_tab_button = _make_tab_button("UpgradesTabButton", "U P G R A D E S")
	_upgrades_tab_button.pressed.connect(func() -> void: set_tab("upgrades"))
	tab_bar.add_child(_upgrades_tab_button)

	_prestige_tab_button = _make_tab_button("PrestigeTabButton", "P R E S T I G E")
	_prestige_tab_button.pressed.connect(func() -> void: set_tab("prestige"))
	tab_bar.add_child(_prestige_tab_button)

	# Soft pastel aqua-to-rose divider rule
	var div_grad := Gradient.new()
	div_grad.set_color(0, Color(0.46, 0.86, 0.92, 0.62))
	div_grad.set_color(1, Color(0.88, 0.46, 0.72, 0.62))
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

	# UPGRADES pane: Scrollable list of UpgradeCard rows
	_upgrades_pane = ScrollContainer.new()
	_upgrades_pane.name = "UpgradeScroll"
	_upgrades_pane.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_upgrades_pane.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_upgrades_pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	root_vbox.add_child(_upgrades_pane)

	_card_list = VBoxContainer.new()
	_card_list.name = "UpgradeCardList"
	_card_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_list.add_theme_constant_override("separation", 16)
	_upgrades_pane.add_child(_card_list)

	_sync_card_count(6)

	# PRESTIGE pane: Horizon Shift Card + 4 Permanent Starlight UpgradeCards
	_prestige_pane = ScrollContainer.new()
	_prestige_pane.name = "PrestigeScroll"
	_prestige_pane.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_prestige_pane.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_prestige_pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_prestige_pane.visible = false
	root_vbox.add_child(_prestige_pane)

	_prestige_vbox = VBoxContainer.new()
	_prestige_vbox.name = "PrestigeCardList"
	_prestige_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_prestige_vbox.add_theme_constant_override("separation", 16)
	_prestige_pane.add_child(_prestige_vbox)

	_prestige_vbox.add_child(_build_horizon_shift_card())
	_sync_prestige_card_count(4)
	_refresh_tab_styles()


func _build_horizon_shift_card() -> PanelContainer:
	var card := PanelContainer.new()
	card.name = "HorizonShiftCard"
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.add_theme_stylebox_override("panel", _make_box_style(
		Color(0.14, 0.06, 0.22, 0.92),
		Color(0.96, 0.78, 0.50, 0.72),
		20,
		22,
		18
	))

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 10)
	card.add_child(vbox)

	var top_row := HBoxContainer.new()
	top_row.add_theme_constant_override("separation", 12)
	vbox.add_child(top_row)

	var title := Label.new()
	title.text = "H O R I Z O N   S H I F T"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	title.add_theme_font_size_override("font_size", 24)
	title.add_theme_color_override("font_color", Color(0.98, 0.86, 0.62, 1.0))
	top_row.add_child(title)

	var shards_pill := PanelContainer.new()
	shards_pill.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	shards_pill.add_theme_stylebox_override("panel", _make_box_style(
		Color(0.24, 0.13, 0.22, 0.94),
		Color(0.96, 0.78, 0.50, 0.82),
		12,
		14,
		6
	))
	top_row.add_child(shards_pill)

	_shards_pill_label = Label.new()
	_shards_pill_label.name = "StoreShardsLabel"
	_shards_pill_label.text = "★ 0"
	_shards_pill_label.add_theme_font_size_override("font_size", 20)
	_shards_pill_label.add_theme_color_override("font_color", Color(0.98, 0.84, 0.52, 1.0))
	shards_pill.add_child(_shards_pill_label)

	var desc := Label.new()
	desc.text = "Reset Energy & run upgrades to earn permanent Starlight Shards. Sky Zone multipliers & Lifetime Best stay unlocked!"
	desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	desc.add_theme_font_size_override("font_size", 18)
	desc.add_theme_color_override("font_color", Color(0.88, 0.78, 0.96, 0.90))
	vbox.add_child(desc)

	_prestige_status_label = Label.new()
	_prestige_status_label.name = "PrestigeStatusLabel"
	_prestige_status_label.text = "Run Peak: 0.0m / 500m"
	_prestige_status_label.add_theme_font_size_override("font_size", 19)
	_prestige_status_label.add_theme_color_override("font_color", Color(0.50, 0.88, 0.94, 0.96))
	vbox.add_child(_prestige_status_label)

	_prestige_button = Button.new()
	_prestige_button.name = "PrestigeButton"
	_prestige_button.text = "REACH 500m TO SHIFT"
	_prestige_button.custom_minimum_size = Vector2(0, 60)
	_prestige_button.focus_mode = Control.FOCUS_NONE
	_prestige_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_prestige_button.add_theme_font_size_override("font_size", 21)

	_prestige_btn_ready = _make_box_style(Color(0.36, 0.12, 0.30, 0.95), Color(0.96, 0.78, 0.50, 0.94), 14, 18, 10)
	_prestige_btn_hover = _make_box_style(Color(0.46, 0.16, 0.38, 0.98), Color(0.98, 0.86, 0.62, 0.98), 14, 18, 10)
	_prestige_btn_pressed = _make_box_style(Color(0.28, 0.09, 0.24, 1.0), Color(0.90, 0.46, 0.74, 0.94), 14, 18, 10)
	_prestige_btn_disabled = _make_box_style(Color(0.11, 0.05, 0.20, 0.78), Color(0.46, 0.28, 0.60, 0.46), 14, 18, 10)

	_prestige_button.add_theme_stylebox_override("normal", _prestige_btn_ready)
	_prestige_button.add_theme_stylebox_override("hover", _prestige_btn_hover)
	_prestige_button.add_theme_stylebox_override("pressed", _prestige_btn_pressed)
	_prestige_button.add_theme_stylebox_override("disabled", _prestige_btn_disabled)
	_prestige_button.add_theme_color_override("font_color", Color(0.99, 0.93, 0.78, 1.0))
	_prestige_button.add_theme_color_override("font_hover_color", Color(1.0, 0.98, 0.92, 1.0))
	_prestige_button.add_theme_color_override("font_pressed_color", Color(0.96, 0.82, 0.88, 1.0))
	_prestige_button.add_theme_color_override("font_disabled_color", Color(0.70, 0.60, 0.82, 0.74))
	_prestige_button.disabled = true
	_prestige_button.pressed.connect(_on_prestige_button_pressed)
	vbox.add_child(_prestige_button)

	return card


func _make_tab_button(node_name: String, label_text: String) -> Button:
	var btn := Button.new()
	btn.name = node_name
	btn.text = label_text
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn.custom_minimum_size = Vector2(0, 50)
	btn.focus_mode = Control.FOCUS_NONE
	btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	btn.add_theme_font_size_override("font_size", 19)
	return btn


func _make_box_style(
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
		_prestige_vbox.add_child(card)
		_prestige_cards.append(card)
	while _prestige_cards.size() > target_count:
		var removed: UpgradeCard = _prestige_cards.pop_back()
		removed.queue_free()


func set_tab(tab_name: String) -> void:
	_ensure_ui()
	var normalized := "prestige" if tab_name == "prestige" else "upgrades"
	_active_tab = normalized
	_upgrades_pane.visible = (_active_tab == "upgrades")
	_prestige_pane.visible = (_active_tab == "prestige")
	_refresh_tab_styles()


func get_active_tab() -> String:
	_ensure_ui()
	return _active_tab


func _refresh_tab_styles() -> void:
	if not _ui_built:
		return
	var is_upgrades := (_active_tab == "upgrades")
	_upgrades_tab_button.add_theme_stylebox_override("normal", _tab_upgrades_active if is_upgrades else _tab_inactive)
	_upgrades_tab_button.add_theme_stylebox_override("hover", _tab_upgrades_active)
	_upgrades_tab_button.add_theme_stylebox_override("pressed", _tab_upgrades_active)
	_upgrades_tab_button.add_theme_color_override("font_color", Color(0.92, 0.99, 1.0, 1.0) if is_upgrades else Color(0.76, 0.70, 0.88, 0.84))

	_prestige_tab_button.text = "P R E S T I G E  ★" if _prestige_highlight else "P R E S T I G E"
	var p_normal := _tab_prestige_active if not is_upgrades else (_tab_prestige_alert if _prestige_highlight else _tab_inactive)
	_prestige_tab_button.add_theme_stylebox_override("normal", p_normal)
	_prestige_tab_button.add_theme_stylebox_override("hover", _tab_prestige_active)
	_prestige_tab_button.add_theme_stylebox_override("pressed", _tab_prestige_active)
	var p_col := Color(0.99, 0.90, 0.66, 1.0) if (not is_upgrades or _prestige_highlight) else Color(0.76, 0.70, 0.88, 0.84)
	_prestige_tab_button.add_theme_color_override("font_color", p_col)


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


func update_store(hud: Dictionary, upgrades: Array, prestige_upgrades: Array = []) -> void:
	_ensure_ui()
	var energy_text := String(hud.get("energy_formatted", "0"))
	_energy_pill_label.text = "%s ⚡" % energy_text

	_sync_card_count(upgrades.size())
	for i in range(upgrades.size()):
		_cards[i].update_data(upgrades[i])

	var can_prestige := bool(hud.get("can_prestige", false))
	var affordable_prestige := int(hud.get("affordable_prestige_count", 0))
	_prestige_highlight = can_prestige or affordable_prestige > 0
	_refresh_tab_styles()

	var shards_fmt := String(hud.get("starlight_shards_formatted", "0"))
	_shards_pill_label.text = "★ %s" % shards_fmt

	var run_peak_fmt := String(hud.get("run_best_altitude_formatted", "0.0m"))
	var min_alt := float(hud.get("prestige_min_altitude", 500.0))
	var min_alt_fmt := "%dm" % int(round(min_alt))
	var pending_fmt := String(hud.get("pending_prestige_shards_formatted", "0"))

	if can_prestige:
		_prestige_status_label.text = "Shift now for +%s ★ Starlight Shards" % pending_fmt
		_prestige_status_label.add_theme_color_override("font_color", Color(0.98, 0.84, 0.52, 0.98))
		_prestige_button.text = "HORIZON SHIFT  (+%s ★)" % pending_fmt
		_prestige_button.disabled = false
		_prestige_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	else:
		_prestige_status_label.text = "Run Peak: %s / %s" % [run_peak_fmt, min_alt_fmt]
		_prestige_status_label.add_theme_color_override("font_color", Color(0.50, 0.88, 0.94, 0.96))
		_prestige_button.text = "REACH %s TO SHIFT" % min_alt_fmt
		_prestige_button.disabled = true
		_prestige_button.mouse_default_cursor_shape = Control.CURSOR_ARROW

	if not prestige_upgrades.is_empty():
		_sync_prestige_card_count(prestige_upgrades.size())
		for i in range(prestige_upgrades.size()):
			var raw: Dictionary = prestige_upgrades[i]
			var card_data := raw.duplicate()
			card_data["cost_formatted"] = "%s ★" % String(raw.get("cost_formatted", "0"))
			card_data["is_unlock"] = false
			card_data["is_maxed"] = false
			card_data["max_level"] = -1
			_prestige_cards[i].update_data(card_data)


func get_cards() -> Array[UpgradeCard]:
	_ensure_ui()
	return _cards


func get_prestige_cards() -> Array[UpgradeCard]:
	_ensure_ui()
	return _prestige_cards


func get_prestige_button() -> Button:
	_ensure_ui()
	return _prestige_button


func _on_card_purchase_requested(key: String) -> void:
	upgrade_selected.emit(key)


func _on_prestige_card_purchase_requested(key: String) -> void:
	prestige_upgrade_selected.emit(key)


func _on_prestige_button_pressed() -> void:
	if not _prestige_button.disabled:
		prestige_requested.emit()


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

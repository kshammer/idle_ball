class_name StoreWindow
extends Control

signal upgrade_selected(key: String)
signal closed()

var _ui_built: bool = false
var _backdrop: ColorRect
var _modal_panel: PanelContainer
var _energy_pill_label: Label
var _close_button: Button
var _scroll: ScrollContainer
var _card_list: VBoxContainer
var _cards: Array[UpgradeCard] = []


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

	var panel_style := StyleBoxFlat.new()
	panel_style.bg_color = Color(0.085, 0.045, 0.17, 0.94)
	panel_style.border_color = Color(0.86, 0.44, 0.72, 0.50)
	panel_style.border_width_left = 2
	panel_style.border_width_top = 2
	panel_style.border_width_right = 2
	panel_style.border_width_bottom = 2
	panel_style.corner_radius_top_left = 28
	panel_style.corner_radius_top_right = 28
	panel_style.corner_radius_bottom_right = 28
	panel_style.corner_radius_bottom_left = 28
	panel_style.content_margin_left = 26
	panel_style.content_margin_right = 26
	panel_style.content_margin_top = 24
	panel_style.content_margin_bottom = 24
	panel_style.shadow_color = Color(0.02, 0.0, 0.08, 0.65)
	panel_style.shadow_size = 24
	_modal_panel.add_theme_stylebox_override("panel", panel_style)
	add_child(_modal_panel)

	var root_vbox := VBoxContainer.new()
	root_vbox.add_theme_constant_override("separation", 18)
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
	var pill_style := StyleBoxFlat.new()
	pill_style.bg_color = Color(0.08, 0.17, 0.27, 0.92)
	pill_style.border_color = Color(0.46, 0.86, 0.92, 0.72)
	pill_style.border_width_left = 2
	pill_style.border_width_top = 2
	pill_style.border_width_right = 2
	pill_style.border_width_bottom = 2
	pill_style.corner_radius_top_left = 14
	pill_style.corner_radius_top_right = 14
	pill_style.corner_radius_bottom_right = 14
	pill_style.corner_radius_bottom_left = 14
	pill_style.content_margin_left = 16
	pill_style.content_margin_right = 16
	pill_style.content_margin_top = 8
	pill_style.content_margin_bottom = 8
	energy_pill.add_theme_stylebox_override("panel", pill_style)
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
	_close_button.add_theme_stylebox_override("normal", _make_close_style(Color(0.14, 0.05, 0.24, 0.90), Color(1.0, 0.26, 0.66, 0.72)))
	_close_button.add_theme_stylebox_override("hover", _make_close_style(Color(0.26, 0.08, 0.38, 0.96), Color(1.0, 0.42, 0.78, 0.95)))
	_close_button.add_theme_stylebox_override("pressed", _make_close_style(Color(0.10, 0.03, 0.18, 0.98), Color(1.0, 0.26, 0.66, 0.85)))
	_close_button.pressed.connect(close_store)
	header.add_child(_close_button)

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

	# Scrollable list of UpgradeCard rows
	_scroll = ScrollContainer.new()
	_scroll.name = "UpgradeScroll"
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	root_vbox.add_child(_scroll)

	_card_list = VBoxContainer.new()
	_card_list.name = "UpgradeCardList"
	_card_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_list.add_theme_constant_override("separation", 16)
	_scroll.add_child(_card_list)

	_sync_card_count(5)


func _make_close_style(bg: Color, border: Color) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.border_width_left = 2
	s.border_width_top = 2
	s.border_width_right = 2
	s.border_width_bottom = 2
	s.corner_radius_top_left = 14
	s.corner_radius_top_right = 14
	s.corner_radius_bottom_right = 14
	s.corner_radius_bottom_left = 14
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


func update_store(hud: Dictionary, upgrades: Array) -> void:
	_ensure_ui()
	var energy_text := String(hud.get("energy_formatted", "0"))
	_energy_pill_label.text = "%s ⚡" % energy_text

	_sync_card_count(upgrades.size())
	for i in range(upgrades.size()):
		_cards[i].update_data(upgrades[i])


func get_cards() -> Array[UpgradeCard]:
	_ensure_ui()
	return _cards


func _on_card_purchase_requested(key: String) -> void:
	upgrade_selected.emit(key)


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

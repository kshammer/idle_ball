class_name UpgradeCard
extends PanelContainer

signal purchase_requested(upgrade_key: String)

const UIStyle := preload("res://scripts/ui_style.gd")

var _upgrade_key: String = ""
var _can_afford: bool = false
var _is_maxed: bool = false
var _is_unlock: bool = false
var _ui_built: bool = false

var _name_label: Label
var _badge_pill: PanelContainer
var _badge_label: Label
var _desc_label: Label
var _effect_label: Label
var _action_button: Button

var _card_style: StyleBoxFlat
var _badge_style: StyleBoxFlat
var _btn_normal: StyleBoxFlat
var _btn_hover: StyleBoxFlat
var _btn_pressed: StyleBoxFlat
var _btn_disabled: StyleBoxFlat


func _ready() -> void:
	_ensure_ui()
	_refresh_visual_state()


func _ensure_ui() -> void:
	if _ui_built:
		return
	_ui_built = true

	mouse_filter = Control.MOUSE_FILTER_PASS
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	custom_minimum_size = Vector2(0, 168)

	_card_style = StyleBoxFlat.new()
	_card_style.set_corner_radius_all(20)
	_card_style.set_border_width_all(2)
	_card_style.content_margin_left = 24
	_card_style.content_margin_right = 20
	_card_style.content_margin_top = 18
	_card_style.content_margin_bottom = 18
	add_theme_stylebox_override("panel", _card_style)

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 18)
	add_child(row)

	# Left column: Name + Badge pill, Description, Effect readout
	var left_col := VBoxContainer.new()
	left_col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	left_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left_col.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	left_col.add_theme_constant_override("separation", 8)
	row.add_child(left_col)

	var top_row := HBoxContainer.new()
	top_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top_row.add_theme_constant_override("separation", 12)
	left_col.add_child(top_row)

	_name_label = Label.new()
	_name_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_name_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_name_label.add_theme_font_override("font", UIStyle.get_font_bold())
	_name_label.add_theme_font_size_override("font_size", UIStyle.FONT_H2)
	_name_label.add_theme_color_override("font_color", Color(0.96, 0.97, 1.0, 1.0))
	top_row.add_child(_name_label)

	_badge_pill = PanelContainer.new()
	_badge_pill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_badge_pill.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_badge_style = StyleBoxFlat.new()
	_badge_style.set_corner_radius_all(12)
	_badge_style.set_border_width_all(1)
	_badge_style.content_margin_left = 12
	_badge_style.content_margin_right = 12
	_badge_style.content_margin_top = 4
	_badge_style.content_margin_bottom = 4
	_badge_pill.add_theme_stylebox_override("panel", _badge_style)
	top_row.add_child(_badge_pill)

	_badge_label = Label.new()
	_badge_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_badge_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_badge_label.add_theme_font_size_override("font_size", UIStyle.FONT_CAPTION)
	_badge_pill.add_child(_badge_label)

	_desc_label = Label.new()
	_desc_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_desc_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_desc_label.add_theme_font_override("font", UIStyle.get_font_regular())
	_desc_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_desc_label.add_theme_constant_override("line_spacing", 4)
	_desc_label.add_theme_color_override("font_color", Color(0.84, 0.76, 0.94, 0.88))
	left_col.add_child(_desc_label)

	_effect_label = Label.new()
	_effect_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_effect_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_effect_label.add_theme_font_override("font", UIStyle.get_font_semibold())
	_effect_label.add_theme_font_size_override("font_size", UIStyle.FONT_BODY)
	_effect_label.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.96))
	left_col.add_child(_effect_label)

	# Right column: Prominent styled Cost / Action Button
	_action_button = Button.new()
	_action_button.name = "PurchaseButton"
	_action_button.mouse_filter = Control.MOUSE_FILTER_PASS
	_action_button.custom_minimum_size = Vector2(218, 104)
	_action_button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_action_button.focus_mode = Control.FOCUS_NONE
	_action_button.action_mode = BaseButton.ACTION_MODE_BUTTON_RELEASE
	_action_button.add_theme_font_override("font", UIStyle.get_font_semibold())
	_action_button.add_theme_font_size_override("font_size", 25)

	_btn_normal = _make_btn_style()
	_btn_hover = _make_btn_style()
	_btn_pressed = _make_btn_style()
	_btn_disabled = _make_btn_style()
	_action_button.add_theme_stylebox_override("normal", _btn_normal)
	_action_button.add_theme_stylebox_override("hover", _btn_hover)
	_action_button.add_theme_stylebox_override("pressed", _btn_pressed)
	_action_button.add_theme_stylebox_override("disabled", _btn_disabled)
	_action_button.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
	_action_button.pressed.connect(_on_action_button_pressed)
	row.add_child(_action_button)


func _make_btn_style() -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.set_corner_radius_all(16)
	s.set_border_width_all(2)
	s.content_margin_left = 14
	s.content_margin_right = 14
	s.content_margin_top = 10
	s.content_margin_bottom = 10
	return s


func update_data(data: Dictionary, bulk_mode: int = 1) -> void:
	_ensure_ui()
	_upgrade_key = String(data.get("key", ""))
	_can_afford = bool(data.get("can_afford", false))
	_is_maxed = bool(data.get("is_maxed", false))
	_is_unlock = bool(data.get("is_unlock", false))

	var level := int(data.get("level", 0))
	var max_level := int(data.get("max_level", -1))
	var cost_text := String(data.get("cost_formatted", "0"))
	var bulk_count := int(data.get("bulk_count", 1))

	_name_label.text = String(data.get("name", "Upgrade"))
	_desc_label.text = String(data.get("description", ""))
	_effect_label.text = String(data.get("effect_label", ""))

	if _is_unlock:
		_badge_label.text = "UNLOCK"
	elif max_level > 0:
		_badge_label.text = "Lv. %d/%d" % [level, max_level]
	else:
		_badge_label.text = "Lv. %d" % level

	if _is_maxed:
		_action_button.text = "OWNED" if max_level == 1 else "MAXED"
	elif _is_unlock:
		_action_button.text = "UNLOCK\n%s" % cost_text
	elif bulk_mode == 0 and _can_afford:
		_action_button.text = "MAX (+%d)\n%s" % [bulk_count, cost_text]
	elif bulk_count > 1:
		_action_button.text = "+%d\n%s" % [bulk_count, cost_text]
	else:
		_action_button.text = cost_text

	_action_button.disabled = (not _can_afford) or _is_maxed
	_refresh_visual_state()


func get_upgrade_key() -> String:
	return _upgrade_key


func get_action_button() -> Button:
	return _action_button


func _on_action_button_pressed() -> void:
	if _can_afford and not _is_maxed and not _upgrade_key.is_empty():
		purchase_requested.emit(_upgrade_key)


func _refresh_visual_state() -> void:
	if not _ui_built:
		return

	if _is_maxed:
		_action_button.mouse_default_cursor_shape = Control.CURSOR_ARROW
		_card_style.bg_color = Color(0.13, 0.065, 0.23, 0.88)
		_card_style.border_color = Color(0.95, 0.78, 0.44, 0.78)
		_badge_style.bg_color = Color(0.24, 0.13, 0.34, 0.92)
		_badge_style.border_color = Color(0.95, 0.78, 0.44, 0.80)
		_badge_label.add_theme_color_override("font_color", Color(0.98, 0.88, 0.60, 0.98))

		_btn_disabled.bg_color = Color(0.24, 0.14, 0.25, 0.92)
		_btn_disabled.border_color = Color(0.95, 0.78, 0.44, 0.92)
		_action_button.add_theme_color_override("font_disabled_color", Color(0.98, 0.84, 0.52, 0.98))
		_name_label.add_theme_color_override("font_color", Color(0.98, 0.95, 1.0, 1.0))
		_desc_label.add_theme_color_override("font_color", Color(0.84, 0.76, 0.94, 0.86))
		_effect_label.add_theme_color_override("font_color", Color(0.97, 0.82, 0.50, 0.98))
	elif _is_unlock and _can_afford:
		# Calm pastel rose-magenta & warm sunset-gold highlight for unlockable milestones
		_action_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		_card_style.bg_color = Color(0.14, 0.065, 0.24, 0.92)
		_card_style.border_color = Color(0.90, 0.52, 0.78, 0.85)
		_badge_style.bg_color = Color(0.34, 0.13, 0.32, 0.94)
		_badge_style.border_color = Color(0.96, 0.80, 0.52, 0.88)
		_badge_label.add_theme_color_override("font_color", Color(0.98, 0.88, 0.64, 1.0))

		var bg := Color(0.34, 0.13, 0.32, 0.94)
		var bdr := Color(0.90, 0.52, 0.78, 0.92)
		_btn_normal.bg_color = bg
		_btn_normal.border_color = bdr
		_btn_hover.bg_color = bg.lightened(0.08)
		_btn_hover.border_color = Color(0.96, 0.80, 0.54, 0.96)
		_btn_pressed.bg_color = bg.darkened(0.08)
		_btn_pressed.border_color = bdr
		_action_button.add_theme_color_override("font_color", Color(0.98, 0.95, 0.98, 1.0))
		_action_button.add_theme_color_override("font_hover_color", Color(1.0, 0.98, 0.94, 1.0))
		_action_button.add_theme_color_override("font_pressed_color", Color(0.96, 0.84, 0.92, 1.0))
		_name_label.add_theme_color_override("font_color", Color(0.98, 0.96, 1.0, 1.0))
		_desc_label.add_theme_color_override("font_color", Color(0.86, 0.78, 0.94, 0.90))
		_effect_label.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.98))
	elif _can_afford:
		_action_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		_card_style.bg_color = Color(0.11, 0.06, 0.21, 0.90)
		_card_style.border_color = Color(0.50, 0.86, 0.92, 0.74)
		_badge_style.bg_color = Color(0.18, 0.095, 0.32, 0.90)
		_badge_style.border_color = Color(0.72, 0.56, 0.92, 0.62)
		_badge_label.add_theme_color_override("font_color", Color(0.90, 0.82, 0.98, 1.0))

		var bg := Color(0.09, 0.23, 0.33, 0.94)
		var bdr := Color(0.50, 0.86, 0.92, 0.90)
		_btn_normal.bg_color = bg
		_btn_normal.border_color = bdr
		_btn_hover.bg_color = bg.lightened(0.08)
		_btn_hover.border_color = bdr.lightened(0.10)
		_btn_pressed.bg_color = bg.darkened(0.08)
		_btn_pressed.border_color = bdr
		_action_button.add_theme_color_override("font_color", Color(0.95, 0.98, 0.99, 1.0))
		_action_button.add_theme_color_override("font_hover_color", Color(1.0, 1.0, 1.0, 1.0))
		_action_button.add_theme_color_override("font_pressed_color", Color(0.82, 0.95, 0.98, 1.0))
		_name_label.add_theme_color_override("font_color", Color(0.96, 0.96, 0.99, 1.0))
		_desc_label.add_theme_color_override("font_color", Color(0.84, 0.76, 0.93, 0.88))
		_effect_label.add_theme_color_override("font_color", Color(0.52, 0.88, 0.94, 0.98))
	else:
		_action_button.mouse_default_cursor_shape = Control.CURSOR_ARROW
		_card_style.bg_color = Color(0.105, 0.05, 0.21, 0.80)
		_card_style.border_color = Color(0.48, 0.28, 0.64, 0.48)
		if _is_unlock:
			_badge_style.bg_color = Color(0.30, 0.10, 0.28, 0.88)
			_badge_style.border_color = Color(0.94, 0.68, 0.46, 0.72)
			_badge_label.add_theme_color_override("font_color", Color(0.98, 0.84, 0.60, 0.94))
		else:
			_badge_style.bg_color = Color(0.16, 0.08, 0.30, 0.85)
			_badge_style.border_color = Color(0.64, 0.44, 0.88, 0.46)
			_badge_label.add_theme_color_override("font_color", Color(0.80, 0.70, 0.94, 0.88))

		_btn_disabled.bg_color = Color(0.10, 0.055, 0.185, 0.76)
		_btn_disabled.border_color = Color(0.42, 0.26, 0.56, 0.48)
		_action_button.add_theme_color_override("font_disabled_color", Color(0.72, 0.64, 0.84, 0.78))
		_name_label.add_theme_color_override("font_color", Color(0.90, 0.85, 0.96, 0.90))
		_desc_label.add_theme_color_override("font_color", Color(0.76, 0.68, 0.86, 0.82))
		_effect_label.add_theme_color_override("font_color", Color(0.52, 0.84, 0.90, 0.78))

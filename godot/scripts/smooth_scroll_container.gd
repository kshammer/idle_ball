class_name SmoothScrollContainer
extends ScrollContainer

## Predictable, anti-nausea ScrollContainer for both desktop mouse and mobile touch.
## Disables Godot 4.5's built-in touch-drag fling (which has 0px default deadzone and
## explodes drag velocity on rapid mouse/touch events, causing scrolling after release)
## and replaces it with direct 1:1 vertical dragging that stops cleanly on release.

const DRAG_DEADZONE_PX := 20.0
const NATIVE_TOUCH_DISABLE_DEADZONE := 1000000

var _pointer_down: bool = false
var _pointer_is_touch: bool = false
var _active_touch_index: int = -1
var _dragging: bool = false
var _press_pos: Vector2 = Vector2.ZERO
var _drag_origin_y: float = 0.0
var _start_scroll_y: float = 0.0
var _pressed_button: BaseButton = null


func _ready() -> void:
	# Neutralize C++ ScrollContainer's internal touch-fling state machine while keeping
	# native mouse-wheel scrolling, VScrollBar thumb dragging, and clipping intact.
	scroll_deadzone = NATIVE_TOUCH_DISABLE_DEADZONE
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED


func _notification(what: int) -> void:
	if what == NOTIFICATION_VISIBILITY_CHANGED:
		if not is_visible_in_tree():
			_reset_drag()
	elif what == NOTIFICATION_APPLICATION_FOCUS_OUT or what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		_reset_drag()


func _input(event: InputEvent) -> void:
	# Ignore synthetic mouse<->touch emulation events (device == -1) so desktop uses
	# native mouse events and mobile uses native touch events without double-handling.
	if event.device == -1:
		return

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index != MOUSE_BUTTON_LEFT:
			return
		if mb.pressed:
			_handle_press(mb.position, false, -1)
		elif _pointer_down and not _pointer_is_touch:
			_handle_release()
		return

	if event is InputEventMouseMotion:
		if not _pointer_down or _pointer_is_touch:
			return
		var mm := event as InputEventMouseMotion
		if (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
			_reset_drag()
			return
		_handle_move(mm.position)
		return

	if event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		if st.pressed:
			if not _pointer_down:
				_handle_press(st.position, true, st.index)
		elif _pointer_down and _pointer_is_touch and st.index == _active_touch_index:
			_handle_release()
		return

	if event is InputEventScreenDrag:
		if not _pointer_down or not _pointer_is_touch:
			return
		var sd := event as InputEventScreenDrag
		if sd.index != _active_touch_index:
			return
		_handle_move(sd.position)


func _handle_press(pos: Vector2, is_touch: bool, touch_index: int) -> void:
	if not is_visible_in_tree():
		return
	if not get_global_rect().has_point(pos):
		return
	var vbar := get_v_scroll_bar()
	if vbar != null and vbar.visible and vbar.get_global_rect().has_point(pos):
		return
	if _is_point_on_excluded_control(self, pos):
		return

	_pointer_down = true
	_pointer_is_touch = is_touch
	_active_touch_index = touch_index
	_dragging = false
	_press_pos = pos
	_drag_origin_y = pos.y
	_start_scroll_y = float(scroll_vertical)
	_pressed_button = _find_button_at(self, pos)


func _handle_move(pos: Vector2) -> void:
	if not is_visible_in_tree():
		_reset_drag()
		return

	var delta := pos - _press_pos
	if not _dragging:
		if absf(delta.y) >= DRAG_DEADZONE_PX and absf(delta.y) >= absf(delta.x):
			_dragging = true
			_drag_origin_y = _press_pos.y + signf(delta.y) * DRAG_DEADZONE_PX
			_start_scroll_y = float(scroll_vertical)
			_cancel_pressed_button()
		else:
			return

	var max_y := _get_max_scroll_y()
	var target_y := clampf(_start_scroll_y - (pos.y - _drag_origin_y), 0.0, max_y)
	scroll_vertical = int(round(target_y))
	var vp := get_viewport()
	if vp != null:
		vp.set_input_as_handled()


func _handle_release() -> void:
	var was_dragging := _dragging
	if was_dragging:
		_cancel_pressed_button()
	_reset_drag()
	if was_dragging:
		var vp := get_viewport()
		if vp != null:
			vp.set_input_as_handled()


func _reset_drag() -> void:
	_pointer_down = false
	_pointer_is_touch = false
	_active_touch_index = -1
	_dragging = false
	_pressed_button = null


func _cancel_pressed_button() -> void:
	if _pressed_button != null and is_instance_valid(_pressed_button):
		if not _pressed_button.toggle_mode and not _pressed_button.disabled:
			_pressed_button.disabled = true
			_pressed_button.disabled = false
	_pressed_button = null


func _get_max_scroll_y() -> float:
	var vbar := get_v_scroll_bar()
	if vbar == null:
		return 0.0
	return maxf(0.0, vbar.max_value - vbar.page)


func _is_point_on_excluded_control(node: Node, pos: Vector2) -> bool:
	for child in node.get_children():
		if child is Control:
			var ctrl := child as Control
			if not ctrl.visible:
				continue
			if (ctrl is Slider or ctrl is LineEdit or ctrl is TextEdit) and ctrl.get_global_rect().has_point(pos):
				return true
			if _is_point_on_excluded_control(ctrl, pos):
				return true
	return false


func _find_button_at(node: Node, pos: Vector2) -> BaseButton:
	var children := node.get_children()
	for i in range(children.size() - 1, -1, -1):
		var child := children[i]
		if child is Control:
			var ctrl := child as Control
			if not ctrl.visible:
				continue
			var found := _find_button_at(ctrl, pos)
			if found != null:
				return found
			if ctrl is BaseButton and ctrl.get_global_rect().has_point(pos):
				return ctrl as BaseButton
	return null

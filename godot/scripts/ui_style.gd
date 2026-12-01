extends RefCounted

# Calibrated 1080 x 1920 Mobile Portrait Type Scale (22px hard floor across all UI)
const FONT_HERO := 80
const FONT_H1 := 36
const FONT_H2 := 30
const FONT_STAT := 28
const FONT_SUBTITLE := 26
const FONT_BODY := 24
const FONT_CAPTION := 22

static var _base_font_regular: Font = null
static var _base_font_semibold: Font = null
static var _base_font_bold: Font = null
static var _font_regular: FontVariation = null
static var _font_semibold: FontVariation = null
static var _font_bold: FontVariation = null
static var _font_tracked: FontVariation = null
static var _font_bold_tracked: FontVariation = null
static var _slider_grabber_cache: Dictionary = {}


static func _make_system_font(weight: int) -> Font:
	var sys := SystemFont.new()
	sys.font_names = PackedStringArray([
		"SF Pro Rounded",
		"Nunito",
		"Quicksand",
		"Inter",
		"Roboto",
		"Noto Sans",
		"DejaVu Sans",
		"Liberation Sans",
		"sans-serif",
	])
	# Use real OS font weights (400 / 600 / 700) with standard FreeType rasterization
	# rather than MSDF + synthetic variation_embolden, which creates self-intersecting
	# contours and punches corrupted missing chunks out of large score digits.
	sys.font_weight = weight
	sys.multichannel_signed_distance_field = false
	sys.subpixel_positioning = TextServer.SUBPIXEL_POSITIONING_AUTO
	sys.antialiasing = TextServer.FONT_ANTIALIASING_GRAY
	if ThemeDB.fallback_font != null:
		sys.fallbacks = [ThemeDB.fallback_font]
	return sys


static func _get_base_font(weight: int) -> Font:
	if weight >= 700:
		if _base_font_bold == null:
			_base_font_bold = _make_system_font(700)
		return _base_font_bold
	if weight >= 600:
		if _base_font_semibold == null:
			_base_font_semibold = _make_system_font(600)
		return _base_font_semibold
	if _base_font_regular == null:
		_base_font_regular = _make_system_font(400)
	return _base_font_regular


static func _tabular_features() -> Dictionary:
	var ts := TextServerManager.get_primary_interface()
	if ts == null:
		return {}
	return {ts.name_to_tag("tnum"): 1}


static func _make_variation(weight: int, spacing: int) -> FontVariation:
	var fv := FontVariation.new()
	fv.base_font = _get_base_font(weight)
	if spacing != 0:
		fv.spacing_glyph = spacing
	# Tabular (fixed-width) digits so live counters never jitter sideways as values change.
	fv.opentype_features = _tabular_features()
	return fv


static func get_font_regular() -> Font:
	if _font_regular == null:
		_font_regular = _make_variation(400, 0)
	return _font_regular


static func get_font_semibold() -> Font:
	if _font_semibold == null:
		_font_semibold = _make_variation(600, 0)
	return _font_semibold


static func get_font_bold() -> Font:
	if _font_bold == null:
		_font_bold = _make_variation(700, 0)
	return _font_bold


static func get_font_tracked() -> Font:
	if _font_tracked == null:
		_font_tracked = _make_variation(600, 4)
	return _font_tracked


static func get_font_bold_tracked() -> Font:
	if _font_bold_tracked == null:
		_font_bold_tracked = _make_variation(700, 4)
	return _font_bold_tracked


static func get_palette(theme_id: int) -> Dictionary:
	match clampi(theme_id, 0, 3):
		1:
			# Kyoto Sakura
			return {
				"glass_bg": Color(0.115, 0.055, 0.145, 0.80),
				"panel_bg": Color(0.110, 0.052, 0.145, 0.96),
				"card_bg": Color(0.145, 0.070, 0.185, 0.90),
				"card_dim_bg": Color(0.125, 0.060, 0.165, 0.82),
				"border": Color(0.94, 0.62, 0.76, 0.48),
				"border_muted": Color(0.68, 0.44, 0.62, 0.46),
				"accent_primary": Color(0.96, 0.68, 0.80, 0.94),
				"accent_primary_bg": Color(0.28, 0.12, 0.24, 0.95),
				"accent_secondary": Color(0.62, 0.88, 0.92, 0.92),
				"accent_secondary_bg": Color(0.12, 0.21, 0.28, 0.94),
				"accent_gold": Color(0.97, 0.82, 0.56, 0.95),
				"accent_gold_bg": Color(0.28, 0.15, 0.24, 0.95),
				"accent_mint": Color(0.60, 0.90, 0.84, 0.94),
				"accent_lavender": Color(0.84, 0.68, 0.94, 0.92),
				"text_primary": Color(0.98, 0.95, 0.97, 0.98),
				"text_secondary": Color(0.90, 0.80, 0.88, 0.88),
				"text_muted": Color(0.74, 0.64, 0.74, 0.78),
				"badge_bg": Color(0.88, 0.46, 0.62, 0.96),
				"badge_border": Color(0.99, 0.88, 0.92, 0.92),
				"shadow": Color(0.86, 0.46, 0.64, 0.30),
			}
		2:
			# Mint Cyber
			return {
				"glass_bg": Color(0.055, 0.105, 0.145, 0.80),
				"panel_bg": Color(0.050, 0.098, 0.140, 0.96),
				"card_bg": Color(0.072, 0.132, 0.185, 0.90),
				"card_dim_bg": Color(0.060, 0.112, 0.160, 0.82),
				"border": Color(0.52, 0.88, 0.82, 0.48),
				"border_muted": Color(0.38, 0.64, 0.68, 0.46),
				"accent_primary": Color(0.54, 0.92, 0.84, 0.94),
				"accent_primary_bg": Color(0.08, 0.25, 0.28, 0.95),
				"accent_secondary": Color(0.68, 0.76, 0.96, 0.92),
				"accent_secondary_bg": Color(0.12, 0.16, 0.30, 0.94),
				"accent_gold": Color(0.95, 0.84, 0.56, 0.95),
				"accent_gold_bg": Color(0.20, 0.18, 0.24, 0.95),
				"accent_mint": Color(0.58, 0.94, 0.86, 0.94),
				"accent_lavender": Color(0.72, 0.74, 0.96, 0.92),
				"text_primary": Color(0.94, 0.98, 0.98, 0.98),
				"text_secondary": Color(0.78, 0.88, 0.90, 0.88),
				"text_muted": Color(0.62, 0.74, 0.78, 0.78),
				"badge_bg": Color(0.84, 0.50, 0.62, 0.96),
				"badge_border": Color(0.96, 0.86, 0.90, 0.92),
				"shadow": Color(0.36, 0.74, 0.72, 0.28),
			}
		3:
			# Warm Amber
			return {
				"glass_bg": Color(0.120, 0.068, 0.120, 0.80),
				"panel_bg": Color(0.115, 0.062, 0.115, 0.96),
				"card_bg": Color(0.152, 0.085, 0.150, 0.90),
				"card_dim_bg": Color(0.130, 0.072, 0.132, 0.82),
				"border": Color(0.94, 0.72, 0.50, 0.50),
				"border_muted": Color(0.66, 0.46, 0.54, 0.46),
				"accent_primary": Color(0.96, 0.78, 0.52, 0.94),
				"accent_primary_bg": Color(0.28, 0.16, 0.18, 0.95),
				"accent_secondary": Color(0.90, 0.58, 0.70, 0.92),
				"accent_secondary_bg": Color(0.26, 0.12, 0.22, 0.94),
				"accent_gold": Color(0.98, 0.85, 0.56, 0.95),
				"accent_gold_bg": Color(0.30, 0.17, 0.18, 0.95),
				"accent_mint": Color(0.64, 0.88, 0.82, 0.94),
				"accent_lavender": Color(0.84, 0.68, 0.88, 0.92),
				"text_primary": Color(0.98, 0.96, 0.94, 0.98),
				"text_secondary": Color(0.90, 0.82, 0.80, 0.88),
				"text_muted": Color(0.74, 0.66, 0.68, 0.78),
				"badge_bg": Color(0.86, 0.48, 0.54, 0.96),
				"badge_border": Color(0.99, 0.88, 0.84, 0.92),
				"shadow": Color(0.84, 0.56, 0.38, 0.30),
			}
		_:
			# 0 = Twilight Vapor (default)
			return {
				"glass_bg": Color(0.085, 0.050, 0.165, 0.80),
				"panel_bg": Color(0.080, 0.045, 0.165, 0.96),
				"card_bg": Color(0.110, 0.060, 0.215, 0.90),
				"card_dim_bg": Color(0.095, 0.050, 0.190, 0.82),
				"border": Color(0.84, 0.48, 0.74, 0.46),
				"border_muted": Color(0.56, 0.38, 0.76, 0.46),
				"accent_primary": Color(0.52, 0.88, 0.94, 0.94),
				"accent_primary_bg": Color(0.09, 0.23, 0.33, 0.95),
				"accent_secondary": Color(0.88, 0.56, 0.80, 0.92),
				"accent_secondary_bg": Color(0.24, 0.11, 0.30, 0.94),
				"accent_gold": Color(0.96, 0.80, 0.52, 0.95),
				"accent_gold_bg": Color(0.26, 0.14, 0.28, 0.95),
				"accent_mint": Color(0.54, 0.90, 0.84, 0.94),
				"accent_lavender": Color(0.76, 0.64, 0.96, 0.92),
				"text_primary": Color(0.95, 0.96, 0.99, 0.98),
				"text_secondary": Color(0.84, 0.78, 0.94, 0.88),
				"text_muted": Color(0.70, 0.64, 0.82, 0.78),
				"badge_bg": Color(0.88, 0.46, 0.62, 0.96),
				"badge_border": Color(0.98, 0.86, 0.90, 0.92),
				"shadow": Color(0.78, 0.42, 0.68, 0.32),
			}


static func make_glass_style(
	bg: Color,
	border: Color,
	radius: int,
	mx: int,
	my: int,
	border_w: int = 2
) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = border
	s.border_width_left = border_w
	s.border_width_top = border_w
	s.border_width_right = border_w
	s.border_width_bottom = border_w
	s.corner_radius_top_left = radius
	s.corner_radius_top_right = radius
	s.corner_radius_bottom_right = radius
	s.corner_radius_bottom_left = radius
	s.content_margin_left = mx
	s.content_margin_right = mx
	s.content_margin_top = my
	s.content_margin_bottom = my
	return s


static func apply_button_states(
	btn: Button,
	bg: Color,
	border: Color,
	radius: int,
	mx: int,
	my: int,
	font_col: Color = Color(0.95, 0.97, 1.0, 0.98),
	disabled_bg: Color = Color(0.10, 0.055, 0.185, 0.76),
	disabled_border: Color = Color(0.42, 0.28, 0.56, 0.46),
	disabled_font: Color = Color(0.70, 0.64, 0.82, 0.78)
) -> void:
	btn.add_theme_stylebox_override("normal", make_glass_style(bg, border, radius, mx, my))
	btn.add_theme_stylebox_override(
		"hover",
		make_glass_style(bg.lightened(0.08), border.lightened(0.10), radius, mx, my)
	)
	btn.add_theme_stylebox_override(
		"pressed",
		make_glass_style(bg.darkened(0.08), border, radius, mx, my)
	)
	btn.add_theme_stylebox_override(
		"disabled",
		make_glass_style(disabled_bg, disabled_border, radius, mx, my)
	)
	btn.add_theme_stylebox_override("focus", StyleBoxEmpty.new())
	btn.add_theme_color_override("font_color", font_col)
	btn.add_theme_color_override("font_hover_color", font_col.lightened(0.06))
	btn.add_theme_color_override("font_pressed_color", font_col.darkened(0.06))
	btn.add_theme_color_override("font_disabled_color", disabled_font)


static func _get_slider_grabber_texture(fill_col: Color, ring_col: Color, cache_key: String) -> ImageTexture:
	if _slider_grabber_cache.has(cache_key):
		return _slider_grabber_cache[cache_key] as ImageTexture
	var sz := 38
	var img := Image.create_empty(sz, sz, false, Image.FORMAT_RGBA8)
	var center := Vector2(float(sz - 1) * 0.5, float(sz - 1) * 0.5)
	var outer_r := 17.5
	var inner_r := 14.0
	for y in range(sz):
		for x in range(sz):
			var d := Vector2(float(x), float(y)).distance_to(center)
			if d <= inner_r - 0.75:
				img.set_pixel(x, y, fill_col)
			elif d <= inner_r + 0.75:
				var t := clampf((d - (inner_r - 0.75)) / 1.5, 0.0, 1.0)
				img.set_pixel(x, y, fill_col.lerp(ring_col, t))
			elif d <= outer_r - 0.75:
				img.set_pixel(x, y, ring_col)
			elif d <= outer_r + 0.75:
				var a := clampf(1.0 - (d - (outer_r - 0.75)) / 1.5, 0.0, 1.0)
				img.set_pixel(x, y, Color(ring_col.r, ring_col.g, ring_col.b, ring_col.a * a))
			else:
				img.set_pixel(x, y, Color(0.0, 0.0, 0.0, 0.0))
	var tex := ImageTexture.create_from_image(img)
	_slider_grabber_cache[cache_key] = tex
	return tex


static func build_app_theme(theme_id: int) -> Theme:
	var pal := get_palette(theme_id)
	var t := Theme.new()
	t.default_font = get_font_regular()
	t.default_font_size = FONT_BODY

	var accent: Color = pal["accent_primary"]
	var accent_sec: Color = pal["accent_secondary"]
	var border_m: Color = pal["border_muted"]
	var card_dim: Color = pal["card_dim_bg"]
	var text_prim: Color = pal["text_primary"]
	var text_muted: Color = pal["text_muted"]

	# Button focus ring suppression (clean glass states handle interaction)
	t.set_stylebox("focus", "Button", StyleBoxEmpty.new())

	# Slim translucent pastel VScrollBar (~10px wide)
	var sb_track := StyleBoxFlat.new()
	sb_track.bg_color = Color(card_dim.r, card_dim.g, card_dim.b, 0.35)
	sb_track.set_corner_radius_all(5)
	sb_track.content_margin_left = 5
	sb_track.content_margin_right = 5
	sb_track.content_margin_top = 2
	sb_track.content_margin_bottom = 2
	t.set_stylebox("scroll", "VScrollBar", sb_track)

	var sb_grab := StyleBoxFlat.new()
	sb_grab.bg_color = Color(accent.r, accent.g, accent.b, 0.42)
	sb_grab.set_corner_radius_all(5)
	t.set_stylebox("grabber", "VScrollBar", sb_grab)

	var sb_grab_hl := StyleBoxFlat.new()
	sb_grab_hl.bg_color = Color(accent.r, accent.g, accent.b, 0.68)
	sb_grab_hl.set_corner_radius_all(5)
	t.set_stylebox("grabber_highlight", "VScrollBar", sb_grab_hl)

	var sb_grab_pr := StyleBoxFlat.new()
	sb_grab_pr.bg_color = Color(accent_sec.r, accent_sec.g, accent_sec.b, 0.82)
	sb_grab_pr.set_corner_radius_all(5)
	t.set_stylebox("grabber_pressed", "VScrollBar", sb_grab_pr)

	# Touch-friendly HSlider (14px pill track + 38x38 pastel circle grabber)
	var sl_track := StyleBoxFlat.new()
	sl_track.bg_color = Color(card_dim.r, card_dim.g, card_dim.b, 0.92)
	sl_track.border_color = Color(border_m.r, border_m.g, border_m.b, 0.60)
	sl_track.set_border_width_all(2)
	sl_track.set_corner_radius_all(7)
	sl_track.content_margin_top = 7
	sl_track.content_margin_bottom = 7
	t.set_stylebox("slider", "HSlider", sl_track)

	var sl_fill := StyleBoxFlat.new()
	sl_fill.bg_color = Color(accent.r, accent.g, accent.b, 0.78)
	sl_fill.set_corner_radius_all(7)
	sl_fill.content_margin_top = 7
	sl_fill.content_margin_bottom = 7
	t.set_stylebox("grabber_area", "HSlider", sl_fill)

	var sl_fill_hl := StyleBoxFlat.new()
	sl_fill_hl.bg_color = Color(accent.r, accent.g, accent.b, 0.92)
	sl_fill_hl.set_corner_radius_all(7)
	sl_fill_hl.content_margin_top = 7
	sl_fill_hl.content_margin_bottom = 7
	t.set_stylebox("grabber_area_highlight", "HSlider", sl_fill_hl)

	var grab_tex := _get_slider_grabber_texture(
		Color(0.95, 0.97, 1.0, 0.98),
		Color(accent.r, accent.g, accent.b, 0.95),
		"n_%d" % clampi(theme_id, 0, 3)
	)
	var grab_hl_tex := _get_slider_grabber_texture(
		Color(1.0, 1.0, 1.0, 1.0),
		Color(accent_sec.r, accent_sec.g, accent_sec.b, 0.98),
		"h_%d" % clampi(theme_id, 0, 3)
	)
	t.set_icon("grabber", "HSlider", grab_tex)
	t.set_icon("grabber_highlight", "HSlider", grab_hl_tex)
	t.set_icon("grabber_disabled", "HSlider", grab_tex)

	# Clean LineEdit normal + focus styling (no default Godot grey/blue flash)
	var le_norm := make_glass_style(
		Color(card_dim.r * 0.78, card_dim.g * 0.78, card_dim.b * 0.85, 0.95),
		Color(border_m.r, border_m.g, border_m.b, 0.68),
		12,
		16,
		10
	)
	var le_focus := make_glass_style(
		Color(card_dim.r * 0.92, card_dim.g * 0.92, card_dim.b * 0.98, 0.98),
		Color(accent.r, accent.g, accent.b, 0.92),
		12,
		16,
		10
	)
	t.set_stylebox("normal", "LineEdit", le_norm)
	t.set_stylebox("focus", "LineEdit", le_focus)
	t.set_stylebox("read_only", "LineEdit", le_norm)
	t.set_color("font_color", "LineEdit", text_prim)
	t.set_color("font_placeholder_color", "LineEdit", text_muted)
	t.set_color("caret_color", "LineEdit", accent)
	t.set_color("selection_color", "LineEdit", Color(accent.r, accent.g, accent.b, 0.34))

	return t

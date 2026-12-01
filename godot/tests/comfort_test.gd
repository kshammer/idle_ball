extends SceneTree

# Anti-nausea regression probe: tabular digits, orb on-screen speed, and discrete zoom steps.

const UIStyle := preload("res://scripts/ui_style.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var f: Font = UIStyle.get_font_bold()
	print("WIDTH 111111=", f.get_string_size("111111", HORIZONTAL_ALIGNMENT_LEFT, -1, 80).x,
		" 000000=", f.get_string_size("000000", HORIZONTAL_ALIGNMENT_LEFT, -1, 80).x)

	var main: Node = (load("res://scenes/main.tscn") as PackedScene).instantiate()
	root.add_child(main)
	await process_frame
	await process_frame
	var sim: Node = main.get_sim()
	var arena = main.get("_arena")
	var save := '{"version":5,"chamber_mode":"SkyClimb","energy":100.0,"total_energy":5000.0,"best_altitude":30.0,"run_best_altitude":30.0,"trampoline":2,"tap_thrust":3,"pulse_charge":1,"impact_value":2,"auto_pulse":1,"completed_challenges":["afk_ascent"]}'
	sim.load_json(save)
	arena.clear_effects()
	var dt := 1.0 / 60.0
	var min_frac := 1.0
	var max_cam_alt := 0.0
	var span_changes := 0
	var last_span: float = arena.get_view_span()
	var changing := false
	var speeds: Array[float] = []
	var last_y: float = arena.get_orb_screen_y()
	for i in range(60 * 90):
		if i % 90 == 0:
			main._on_playfield_tapped()
		main._process(dt)
		var r: Rect2 = arena.get_playfield_rect()
		var y: float = arena.get_orb_screen_y()
		max_cam_alt = maxf(max_cam_alt, arena.get_camera_altitude())
		if i > 120:
			min_frac = minf(min_frac, (y - r.position.y) / r.size.y)
			speeds.append(absf(y - last_y) / dt)
		last_y = y
		var sp: float = arena.get_view_span()
		var now_changing := absf(sp - last_span) > 1e-4
		if now_changing and not changing:
			span_changes += 1
		changing = now_changing
		last_span = sp
	speeds.sort()
	var p50_speed := speeds[speeds.size() / 2]
	var p95_speed := speeds[int(speeds.size() * 0.95)]
	print("PROBE min_orb_frac_from_top=%.3f max_cam_alt=%.1f span_change_episodes=%d final_span=%.1f p50_px_per_s=%.0f p95_px_per_s=%.0f rect_h=%.0f" % [min_frac, max_cam_alt, span_changes, last_span, p50_speed, p95_speed, arena.get_playfield_rect().size.y])
	main.queue_free()
	await process_frame
	var ok := f.get_string_size("111111", HORIZONTAL_ALIGNMENT_LEFT, -1, 80).x == f.get_string_size("000000", HORIZONTAL_ALIGNMENT_LEFT, -1, 80).x
	ok = ok and max_cam_alt > 20.0 and p95_speed < 1000.0 and span_changes <= 12 and min_frac > 0.12
	if ok:
		print("COMFORT_TEST_PASSED")
		quit(0)
	else:
		printerr("COMFORT_TEST_FAILED")
		quit(1)

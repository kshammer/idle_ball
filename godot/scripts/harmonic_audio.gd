class_name HarmonicAudio
extends Node

const MIX_RATE := 22050.0
const BUFFER_LENGTH := 0.08
const MAX_VOICES := 12
const BOUNCE_MIN_INTERVAL_SEC := 0.045
const VOICE_FADEOUT_SEC := 0.014

# Warm C major pentatonic across two octaves
const PENTATONIC_HZ := [
	220.00, 261.63, 293.66, 329.63, 392.00,
	440.00, 523.25, 587.33, 659.25, 783.99,
]

var _player: AudioStreamPlayer
var _muted: bool = false
var _ambient_enabled: bool = true
var _ambient_gain: float = 0.0
var _altitude_mood: float = 0.0
var _amb_phase_c: float = 0.0
var _amb_phase_g: float = 0.0
var _amb_phase_d: float = 0.0
var _amb_lfo: float = 0.0
var _volume_linear: float = 0.85
var _instrument: int = 0 # 0 = Vapor Sine, 1 = Lo-Fi Rhodes, 2 = Dream Pad
var _voices: Array[Dictionary] = []
var _last_bounce_time_sec: float = -10.0
var _elapsed_sec: float = 0.0


func _ready() -> void:
	var gen := AudioStreamGenerator.new()
	gen.mix_rate = MIX_RATE
	gen.buffer_length = BUFFER_LENGTH

	_player = AudioStreamPlayer.new()
	_player.name = "SynthPlayer"
	_player.stream = gen
	_apply_volume_db()
	add_child(_player)
	if AudioServer.get_driver_name() != "Dummy":
		_player.play()


func _exit_tree() -> void:
	_voices.clear()
	if is_instance_valid(_player):
		if _player.playing:
			_player.stop()
		_player.stream = null


func _process(delta: float) -> void:
	_elapsed_sec += delta
	if not is_instance_valid(_player) or not _player.playing:
		return

	var raw_playback := _player.get_stream_playback()
	if raw_playback == null or not (raw_playback is AudioStreamGeneratorPlayback):
		return
	var playback := raw_playback as AudioStreamGeneratorPlayback

	var frames_available := playback.get_frames_available()
	if frames_available <= 0:
		return

	# Always feed silent frames when idle and ambient pad is fully ramped down to prevent underrun clicks
	var ambient_target := 1.0 if (_ambient_enabled and not _muted) else 0.0
	if (_muted or (_voices.is_empty() and not _ambient_enabled)) and _ambient_gain <= 0.0005 and ambient_target <= 0.0:
		_ambient_gain = 0.0
		for _i in range(frames_available):
			playback.push_frame(Vector2.ZERO)
		return

	var inv_rate := 1.0 / MIX_RATE
	var ramp_step := 2.0 * inv_rate # 0.5s smooth click-free ramp
	for _i in range(frames_available):
		var sample := 0.0
		if _ambient_gain < ambient_target:
			_ambient_gain = minf(ambient_target, _ambient_gain + ramp_step)
		elif _ambient_gain > ambient_target:
			_ambient_gain = maxf(ambient_target, _ambient_gain - ramp_step)

		if _ambient_gain > 0.0001:
			_amb_lfo = fmod(_amb_lfo + TAU * 0.07 * inv_rate, TAU)
			var breath := 0.72 + 0.28 * sin(_amb_lfo)
			var d4_mix := 0.14 + 0.36 * _altitude_mood
			var pad := (
				sin(_amb_phase_c) * 0.56
				+ sin(_amb_phase_g) * 0.30
				+ sin(_amb_phase_d) * d4_mix * 0.28
			) * breath * 0.030 * _ambient_gain
			sample += pad
			_amb_phase_c = fmod(_amb_phase_c + TAU * 130.81 * inv_rate, TAU)
			_amb_phase_g = fmod(_amb_phase_g + TAU * 196.00 * inv_rate, TAU)
			_amb_phase_d = fmod(_amb_phase_d + TAU * 293.66 * inv_rate, TAU)

		for v_idx in range(_voices.size() - 1, -1, -1):
			var v := _voices[v_idx]
			var delay: float = v["delay"]
			if delay > 0.0:
				v["delay"] = delay - inv_rate
				continue

			var age: float = v["age"]
			var duration: float = v["duration"]
			var fade_rem: float = v["fade_out"]
			if age >= duration:
				_voices.remove_at(v_idx)
				continue

			var fade_gain := 1.0
			if fade_rem >= 0.0:
				fade_rem -= inv_rate
				if fade_rem <= 0.0:
					_voices.remove_at(v_idx)
					continue
				v["fade_out"] = fade_rem
				fade_gain = clampf(fade_rem / VOICE_FADEOUT_SEC, 0.0, 1.0)

			var freq: float = v["freq"]
			var freq_end: float = v.get("freq_end", freq)
			var cur_freq := lerpf(freq, freq_end, clampf(age / maxf(duration, 0.01), 0.0, 1.0))
			var phase: float = v["phase"]
			var amp: float = v["amp"]
			var decay: float = v["decay"]
			var harmonic_mix: float = v["harmonic_mix"]
			var attack_sec: float = v["attack"]

			var attack := minf(1.0, age / maxf(attack_sec, 0.002))
			var env := attack * exp(-age * decay) * fade_gain
			var wave := 0.0
			if _instrument == 1:
				# Lo-Fi Rhodes: warm fundamental + gentle decaying electric-piano bell tines
				wave = (
					sin(phase)
					+ harmonic_mix * 0.85 * sin(phase * 2.0) * exp(-age * (decay * 1.4))
					+ 0.16 * sin(phase * 3.0) * exp(-age * 16.0)
					+ 0.07 * sin(phase * 4.0) * exp(-age * 24.0)
				)
			elif _instrument == 2:
				# Dream Pad: velvety fundamental + warm fifth shimmer & soft octave tail
				var pad_attack := minf(1.0, age / maxf(attack_sec * 2.4, 0.018))
				env = pad_attack * exp(-age * (decay * 0.68)) * fade_gain
				wave = (
					sin(phase) * 0.86
					+ 0.22 * sin(phase * 1.5) * exp(-age * (decay * 0.9))
					+ harmonic_mix * 0.90 * sin(phase * 2.0) * exp(-age * (decay * 1.2))
				)
			else:
				# Vapor Sine: pure velvety sine + soft 2nd harmonic
				wave = sin(phase) + harmonic_mix * sin(phase * 2.0) * exp(-age * (decay * 1.6))
			sample += wave * amp * env

			v["phase"] = fmod(phase + TAU * cur_freq * inv_rate, TAU)
			v["age"] = age + inv_rate

		# Smooth soft-clip limiter
		sample = tanh(sample * 0.80) * 0.60
		playback.push_frame(Vector2(sample, sample))


func set_muted(muted: bool) -> void:
	_muted = muted
	if _muted:
		for v in _voices:
			if float(v["fade_out"]) < 0.0:
				v["fade_out"] = VOICE_FADEOUT_SEC


func is_muted() -> bool:
	return _muted


func set_ambient_enabled(enabled: bool) -> void:
	_ambient_enabled = enabled


func is_ambient_enabled() -> bool:
	return _ambient_enabled


func set_altitude_mood(mood: float) -> void:
	_altitude_mood = clampf(mood, 0.0, 1.0)


func set_volume_linear(vol: float) -> void:
	_volume_linear = clampf(vol, 0.0, 1.0)
	_apply_volume_db()


func get_volume_linear() -> float:
	return _volume_linear


func _apply_volume_db() -> void:
	if not is_instance_valid(_player):
		return
	if _volume_linear <= 0.005:
		_player.volume_db = -80.0
	else:
		_player.volume_db = -8.5 + linear_to_db(_volume_linear)


func set_instrument(idx: int) -> void:
	_instrument = clampi(idx, 0, 2)


func get_instrument() -> int:
	return _instrument


func play_bounce(norm_pos: float, speed_ratio: float) -> void:
	if _muted:
		return
	if _elapsed_sec - _last_bounce_time_sec < BOUNCE_MIN_INTERVAL_SEC:
		return
	_last_bounce_time_sec = _elapsed_sec

	var clamped_pos := clampf(norm_pos, 0.0, 1.0)
	var note_idx := clampi(int(round(clamped_pos * float(PENTATONIC_HZ.size() - 1))), 0, PENTATONIC_HZ.size() - 1)
	var freq: float = PENTATONIC_HZ[note_idx]
	var spd := clampf(speed_ratio, 0.35, 1.8)
	var amp := lerpf(0.11, 0.19, clampf(spd / 1.4, 0.0, 1.0))
	var harmonic := lerpf(0.08, 0.18, clampf(spd / 1.5, 0.0, 1.0))

	_spawn_voice(freq, amp, 0.38, 8.5, harmonic, 0.0, 0.010)


func play_tap() -> void:
	if _muted:
		return
	# Warm, velvety lo-fi 2-voice sine pluck (smooth on rapid clicks)
	_spawn_voice(220.00, 0.16, 0.42, 7.2, 0.10, 0.0, 0.010)
	_spawn_voice(329.63, 0.10, 0.36, 8.2, 0.08, 0.010, 0.012)


func play_upgrade() -> void:
	if _muted:
		return
	# Gentle ascending pastel chime
	_spawn_voice(392.00, 0.14, 0.36, 8.2, 0.12, 0.0, 0.010)
	_spawn_voice(523.25, 0.14, 0.38, 7.8, 0.12, 0.055, 0.010)
	_spawn_voice(659.25, 0.15, 0.46, 7.0, 0.14, 0.110, 0.010)


func play_perfect_bounce() -> void:
	if _muted:
		return
	# Luminous warm Cmaj9 pentatonic shimmer chord
	_spawn_voice(261.63, 0.16, 0.48, 5.8, 0.14, 0.0, 0.010)
	_spawn_voice(392.00, 0.14, 0.50, 5.6, 0.12, 0.025, 0.010)
	_spawn_voice(587.33, 0.13, 0.55, 5.2, 0.16, 0.055, 0.012)


func play_ring_collect(ring_index: int) -> void:
	if _muted:
		return
	var idx := clampi(ring_index % PENTATONIC_HZ.size(), 0, PENTATONIC_HZ.size() - 1)
	var base_hz: float = PENTATONIC_HZ[idx]
	_spawn_voice(base_hz * 1.5, 0.11, 0.40, 7.0, 0.18, 0.0, 0.008)
	_spawn_voice(base_hz * 2.0, 0.08, 0.44, 6.4, 0.10, 0.032, 0.010)


func play_meteor_slam(intensity: float) -> void:
	if _muted:
		return
	var power := clampf(intensity, 0.25, 1.0)
	# Velvety low-octave sub-thump glide (no harsh clip)
	_spawn_voice(104.0, 0.22 * power, 0.34, 7.5, 0.08, 0.0, 0.006, 52.0)


func play_rocket_ignite(is_stage_two: bool) -> void:
	if _muted:
		return
	if is_stage_two:
		_spawn_voice(220.0, 0.12, 0.58, 4.2, 0.18, 0.0, 0.030, 440.0)
		_spawn_voice(329.63, 0.10, 0.62, 4.0, 0.14, 0.040, 0.030, 659.25)
	else:
		_spawn_voice(164.81, 0.11, 0.46, 5.0, 0.16, 0.0, 0.025, 293.66)


func play_comet_chime() -> void:
	if _muted:
		return
	# 4-note ascending dreamy Cmaj9 harp arpeggio (C5 - E5 - B5 - D6)
	_spawn_voice(523.25, 0.13, 0.56, 5.4, 0.14, 0.000, 0.008)
	_spawn_voice(659.25, 0.12, 0.60, 5.2, 0.14, 0.045, 0.008)
	_spawn_voice(987.77, 0.11, 0.66, 4.8, 0.12, 0.090, 0.010)
	_spawn_voice(1174.66, 0.10, 0.74, 4.4, 0.10, 0.135, 0.010)


func play_updraft_swell(band_index: int) -> void:
	if _muted:
		return
	# Velvety rising harmonic fifth transposed smoothly by updraft band index
	var idx := clampi(band_index, 0, 5)
	var ratio := pow(2.0, float(idx * 2) / 12.0)
	_spawn_voice(220.00 * ratio, 0.11, 0.62, 4.4, 0.12, 0.000, 0.028, 293.66 * ratio)
	_spawn_voice(329.63 * ratio, 0.10, 0.68, 4.0, 0.14, 0.050, 0.032, 440.00 * ratio)


func play_zone_discovery(zone_index: int) -> void:
	if _muted:
		return
	# Dreamy 4-note rising pentatonic swell transposed smoothly upward by zone index
	var semitone_shift := clampi(zone_index, 0, 8)
	var ratio := pow(2.0, float(semitone_shift) / 12.0)
	_spawn_voice(261.63 * ratio, 0.13, 0.85, 3.2, 0.12, 0.000, 0.036)
	_spawn_voice(329.63 * ratio, 0.12, 0.90, 3.0, 0.12, 0.065, 0.036)
	_spawn_voice(392.00 * ratio, 0.12, 0.95, 2.9, 0.14, 0.130, 0.040)
	_spawn_voice(587.33 * ratio, 0.11, 1.05, 2.7, 0.14, 0.195, 0.044)


func play_prestige_chord() -> void:
	if _muted:
		return
	# Expansive 4-note Vaporwave twilight swell
	_spawn_voice(220.00, 0.14, 0.85, 3.2, 0.12, 0.0, 0.040)
	_spawn_voice(329.63, 0.13, 0.85, 3.2, 0.12, 0.070, 0.040)
	_spawn_voice(440.00, 0.13, 0.90, 3.0, 0.14, 0.140, 0.040)
	_spawn_voice(659.25, 0.12, 1.00, 2.8, 0.16, 0.210, 0.045)


func _spawn_voice(
	freq: float,
	amp: float,
	duration: float,
	decay: float,
	harmonic_mix: float,
	delay: float,
	attack: float = 0.008,
	freq_end: float = -1.0
) -> void:
	var active_count := 0
	for v in _voices:
		if float(v["fade_out"]) < 0.0:
			active_count += 1
	if active_count >= MAX_VOICES:
		for v in _voices:
			if float(v["fade_out"]) < 0.0:
				v["fade_out"] = VOICE_FADEOUT_SEC
				break
	_voices.append({
		"freq": freq,
		"freq_end": freq if freq_end <= 0.0 else freq_end,
		"phase": 0.0,
		"amp": amp,
		"age": 0.0,
		"duration": duration,
		"decay": decay,
		"harmonic_mix": harmonic_mix,
		"delay": delay,
		"attack": attack,
		"fade_out": -1.0,
	})

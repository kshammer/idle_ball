extends Node

## App Store / Google Play billing & opt-in rewarded ad service bridge.
## Automatically connects to native Android (GodotGooglePlayBilling / AdMob) or
## iOS (InAppStore / StoreKit 2) singletons when exported to mobile, and provides
## a clean zero-friction fallback on desktop / headless runs.

const SUPPORTER_PRODUCT_ID := "cosmic_pulse_supporter_pack"

var _native_billing: Object = null
var _native_ads: Object = null
var _pending_purchase_cb: Callable = Callable()
var _pending_restore_cb: Callable = Callable()
var _pending_ad_cb: Callable = Callable()


func _ready() -> void:
	_detect_native_singletons()


func _detect_native_singletons() -> void:
	if Engine.has_singleton("GodotGooglePlayBilling"):
		_native_billing = Engine.get_singleton("GodotGooglePlayBilling")
	elif Engine.has_singleton("InAppStore"):
		_native_billing = Engine.get_singleton("InAppStore")

	if Engine.has_singleton("AdMob"):
		_native_ads = Engine.get_singleton("AdMob")
	elif Engine.has_singleton("UnityAds"):
		_native_ads = Engine.get_singleton("UnityAds")


func is_native_billing_available() -> bool:
	return _native_billing != null


func request_rewarded_ad(placement: String, on_complete: Callable) -> void:
	if not on_complete.is_valid():
		return
	if _native_ads != null and _native_ads.has_method("show_rewarded_ad"):
		_pending_ad_cb = on_complete
		_native_ads.call("show_rewarded_ad", placement)
		return
	# Desktop / preview / headless fallback grants opt-in boost cleanly
	on_complete.call(true)


func purchase_supporter_pack(on_complete: Callable) -> void:
	if not on_complete.is_valid():
		return
	if _native_billing != null and _native_billing.has_method("purchase"):
		_pending_purchase_cb = on_complete
		_native_billing.call("purchase", SUPPORTER_PRODUCT_ID)
		return
	# Desktop / preview / headless fallback unlocks Supporter Pack cleanly
	on_complete.call(true)


func restore_purchases(on_complete: Callable) -> void:
	if not on_complete.is_valid():
		return
	if _native_billing != null and _native_billing.has_method("queryPurchases"):
		_pending_restore_cb = on_complete
		_native_billing.call("queryPurchases", "inapp")
		return
	on_complete.call(false)


func notify_native_ad_completed(rewarded: bool) -> void:
	if _pending_ad_cb.is_valid():
		var cb := _pending_ad_cb
		_pending_ad_cb = Callable()
		cb.call(rewarded)


func notify_native_purchase_completed(success: bool) -> void:
	if _pending_purchase_cb.is_valid():
		var cb := _pending_purchase_cb
		_pending_purchase_cb = Callable()
		cb.call(success)


func notify_native_restore_completed(owned: bool) -> void:
	if _pending_restore_cb.is_valid():
		var cb := _pending_restore_cb
		_pending_restore_cb = Callable()
		cb.call(owned)

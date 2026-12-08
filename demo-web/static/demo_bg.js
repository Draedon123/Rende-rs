//#region exports

export function start() {
    wasm.start();
}

//#endregion

//#region wasm imports
export function __wbg_Window_0a3317a0ead8de46() { return logError(function (arg0) {
    const ret = arg0.Window;
    return ret;
}, arguments); }
export function __wbg___wbindgen_debug_string_f249a2a76caa9a55(arg0, arg1) {
    const ret = debugString(arg1);
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg___wbindgen_is_function_741ff2bb612836f5(arg0) {
    const ret = typeof(arg0) === 'function';
    _assertBoolean(ret);
    return ret;
}
export function __wbg___wbindgen_is_undefined_be5b34249ff1fc15(arg0) {
    const ret = arg0 === undefined;
    _assertBoolean(ret);
    return ret;
}
export function __wbg___wbindgen_rethrow_d953c34c2e20677f(arg0) {
    throw arg0;
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg__wbg_cb_unref_09736879a3f67559() { return logError(function (arg0) {
    arg0._wbg_cb_unref();
}, arguments); }
export function __wbg_abort_f8d1589eb0c65ee2() { return logError(function (arg0) {
    arg0.abort();
}, arguments); }
export function __wbg_activeElement_6c30fe7fda33ef51() { return logError(function (arg0) {
    const ret = arg0.activeElement;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_addEventListener_847fd86b8c33ec43() { return handleError(function (arg0, arg1, arg2, arg3) {
    arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);
}, arguments); }
export function __wbg_addListener_2b9e33a7d961fe62() { return handleError(function (arg0, arg1) {
    arg0.addListener(arg1);
}, arguments); }
export function __wbg_altKey_423da1d67b588078() { return logError(function (arg0) {
    const ret = arg0.altKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_altKey_f158b37d4bccf5ff() { return logError(function (arg0) {
    const ret = arg0.altKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_animate_8f41e2f47c7d04ab() { return logError(function (arg0, arg1, arg2) {
    const ret = arg0.animate(arg1, arg2);
    return ret;
}, arguments); }
export function __wbg_appendChild_dbf7ad2f48413560() { return handleError(function (arg0, arg1) {
    const ret = arg0.appendChild(arg1);
    return ret;
}, arguments); }
export function __wbg_blockSize_4a396ef99671a8a3() { return logError(function (arg0) {
    const ret = arg0.blockSize;
    return ret;
}, arguments); }
export function __wbg_body_5f971cbc6950ca4f() { return logError(function (arg0) {
    const ret = arg0.body;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_brand_f6daadda82638256() { return logError(function (arg0, arg1) {
    const ret = arg1.brand;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_brands_2780bfb7d7c2c92d() { return logError(function (arg0) {
    const ret = arg0.brands;
    return ret;
}, arguments); }
export function __wbg_button_653210370515dd71() { return logError(function (arg0) {
    const ret = arg0.button;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_buttons_6c3569a451cd3176() { return logError(function (arg0) {
    const ret = arg0.buttons;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_call_a410eb4b59ed5965() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.call(arg1, arg2);
    return ret;
}, arguments); }
export function __wbg_cancelAnimationFrame_c0d19c5f7cfd7aae() { return handleError(function (arg0, arg1) {
    arg0.cancelAnimationFrame(arg1);
}, arguments); }
export function __wbg_cancelIdleCallback_ed6031e1cbe9b149() { return logError(function (arg0, arg1) {
    arg0.cancelIdleCallback(arg1 >>> 0);
}, arguments); }
export function __wbg_cancel_65f38182e2eeac5c() { return logError(function (arg0) {
    arg0.cancel();
}, arguments); }
export function __wbg_catch_fd4c7ea14fde9d83() { return logError(function (arg0, arg1) {
    const ret = arg0.catch(arg1);
    return ret;
}, arguments); }
export function __wbg_clearTimeout_fd2c5dfcf4c67f84() { return logError(function (arg0, arg1) {
    arg0.clearTimeout(arg1);
}, arguments); }
export function __wbg_close_ba88eb9a9b3180c7() { return logError(function (arg0) {
    arg0.close();
}, arguments); }
export function __wbg_code_f0359f3273037430() { return logError(function (arg0, arg1) {
    const ret = arg1.code;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_contains_743aa7c94499c269() { return logError(function (arg0, arg1) {
    const ret = arg0.contains(arg1);
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_contentRect_efd2ab04babd2afb() { return logError(function (arg0) {
    const ret = arg0.contentRect;
    return ret;
}, arguments); }
export function __wbg_createElement_de4a31ed2fb252be() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.createElement(getStringFromWasm0(arg1, arg2));
    return ret;
}, arguments); }
export function __wbg_createObjectURL_45693a1454d24dac() { return handleError(function (arg0, arg1) {
    const ret = URL.createObjectURL(arg1);
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_ctrlKey_97b77227d0599549() { return logError(function (arg0) {
    const ret = arg0.ctrlKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_ctrlKey_b7978e4cf78dc62b() { return logError(function (arg0) {
    const ret = arg0.ctrlKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_debug_29e5044b8c3730bb() { return logError(function (arg0) {
    console.debug(arg0);
}, arguments); }
export function __wbg_deltaMode_d2ba7673c0228446() { return logError(function (arg0) {
    const ret = arg0.deltaMode;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_deltaX_6ad2483f3f4c0349() { return logError(function (arg0) {
    const ret = arg0.deltaX;
    return ret;
}, arguments); }
export function __wbg_deltaY_37dc0a54748a91f4() { return logError(function (arg0) {
    const ret = arg0.deltaY;
    return ret;
}, arguments); }
export function __wbg_devicePixelContentBoxSize_762c920a20c8b97f() { return logError(function (arg0) {
    const ret = arg0.devicePixelContentBoxSize;
    return ret;
}, arguments); }
export function __wbg_devicePixelRatio_90ee4024cee5d5f4() { return logError(function (arg0) {
    const ret = arg0.devicePixelRatio;
    return ret;
}, arguments); }
export function __wbg_disconnect_098ee921e4c012a2() { return logError(function (arg0) {
    arg0.disconnect();
}, arguments); }
export function __wbg_disconnect_cfb0d06aca1c1b50() { return logError(function (arg0) {
    arg0.disconnect();
}, arguments); }
export function __wbg_document_3b5c3071b43e97ee() { return logError(function (arg0) {
    const ret = arg0.document;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_error_757e9472f8410341() { return logError(function (arg0, arg1) {
    let deferred0_0;
    let deferred0_1;
    try {
        deferred0_0 = arg0;
        deferred0_1 = arg1;
        console.error(getStringFromWasm0(arg0, arg1));
    } finally {
        wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
    }
}, arguments); }
export function __wbg_error_9b95f63d905893d2() { return logError(function (arg0, arg1) {
    console.error(arg0, arg1);
}, arguments); }
export function __wbg_error_d1fc0193610e0e39() { return logError(function (arg0) {
    console.error(arg0);
}, arguments); }
export function __wbg_exitFullscreen_794b11803d43004f() { return logError(function (arg0) {
    arg0.exitFullscreen();
}, arguments); }
export function __wbg_focus_d5e2fdbdb56416f0() { return handleError(function (arg0) {
    arg0.focus();
}, arguments); }
export function __wbg_fullscreenElement_ecd845ac09ed38dc() { return logError(function (arg0) {
    const ret = arg0.fullscreenElement;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_getCoalescedEvents_1a5b79e404343ee4() { return logError(function (arg0) {
    const ret = arg0.getCoalescedEvents();
    return ret;
}, arguments); }
export function __wbg_getCoalescedEvents_3744f7436b47befb() { return logError(function (arg0) {
    const ret = arg0.getCoalescedEvents;
    return ret;
}, arguments); }
export function __wbg_getComputedStyle_3be93eadae0000a9() { return handleError(function (arg0, arg1) {
    const ret = arg0.getComputedStyle(arg1);
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_getElementById_7ee213db584f37b0() { return logError(function (arg0, arg1, arg2) {
    const ret = arg0.getElementById(getStringFromWasm0(arg1, arg2));
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_getOwnPropertyDescriptor_91249f9236d5b666() { return logError(function (arg0, arg1) {
    const ret = Object.getOwnPropertyDescriptor(arg0, arg1);
    return ret;
}, arguments); }
export function __wbg_getPropertyValue_c0aae8b8341401f1() { return handleError(function (arg0, arg1, arg2, arg3) {
    const ret = arg1.getPropertyValue(getStringFromWasm0(arg2, arg3));
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_get_d7176cfb76d71114() { return logError(function (arg0, arg1) {
    const ret = arg0[arg1 >>> 0];
    return ret;
}, arguments); }
export function __wbg_get_unchecked_e6325ad374eff861() { return logError(function (arg0, arg1) {
    const ret = arg0[arg1 >>> 0];
    return ret;
}, arguments); }
export function __wbg_height_4e985809fcad22ec() { return logError(function (arg0) {
    const ret = arg0.height;
    return ret;
}, arguments); }
export function __wbg_info_ef9e889444913d2f() { return logError(function (arg0) {
    console.info(arg0);
}, arguments); }
export function __wbg_inlineSize_0be24bd91656e021() { return logError(function (arg0) {
    const ret = arg0.inlineSize;
    return ret;
}, arguments); }
export function __wbg_instanceof_Window_5cf453f5639aa1a2() { return logError(function (arg0) {
    let result;
    try {
        result = arg0 instanceof Window;
    } catch (_) {
        result = false;
    }
    const ret = result;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_isIntersecting_ec9e594039aba037() { return logError(function (arg0) {
    const ret = arg0.isIntersecting;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_is_2248ff2b575d60c7() { return logError(function (arg0, arg1) {
    const ret = Object.is(arg0, arg1);
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_key_76125a528069feff() { return logError(function (arg0, arg1) {
    const ret = arg1.key;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_length_b03a0fabb109b1e9() { return logError(function (arg0) {
    const ret = arg0.length;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_location_1c5fe5c54f34cfc2() { return logError(function (arg0) {
    const ret = arg0.location;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_log_ff86bbb34c295e21() { return logError(function (arg0) {
    console.log(arg0);
}, arguments); }
export function __wbg_matchMedia_b53687d22ec43649() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.matchMedia(getStringFromWasm0(arg1, arg2));
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_matches_a47c420646498c64() { return logError(function (arg0) {
    const ret = arg0.matches;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_media_a175d27456ed4b5f() { return logError(function (arg0, arg1) {
    const ret = arg1.media;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_metaKey_33c588e07fd74724() { return logError(function (arg0) {
    const ret = arg0.metaKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_metaKey_34b378e7ba352fd6() { return logError(function (arg0) {
    const ret = arg0.metaKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_movementX_afc28e8e2f7045f9() { return logError(function (arg0) {
    const ret = arg0.movementX;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_movementY_1edbf6740a40c7d6() { return logError(function (arg0) {
    const ret = arg0.movementY;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_navigator_c17f443a6fe5d38d() { return logError(function (arg0) {
    const ret = arg0.navigator;
    return ret;
}, arguments); }
export function __wbg_new_4f75c2b453083268() { return handleError(function () {
    const ret = new MessageChannel();
    return ret;
}, arguments); }
export function __wbg_new_5f28518387ad0e34() { return handleError(function () {
    const ret = new AbortController();
    return ret;
}, arguments); }
export function __wbg_new_b9daede95aa58c54() { return handleError(function (arg0) {
    const ret = new IntersectionObserver(arg0);
    return ret;
}, arguments); }
export function __wbg_new_bb74001155cb8ca8() { return logError(function () {
    const ret = new Error();
    return ret;
}, arguments); }
export function __wbg_new_bdf613c6b0b3d702() { return handleError(function (arg0) {
    const ret = new ResizeObserver(arg0);
    return ret;
}, arguments); }
export function __wbg_new_cd4348290afae586() { return logError(function () {
    const ret = new Object();
    return ret;
}, arguments); }
export function __wbg_new_df63236ec481fcd7() { return handleError(function (arg0, arg1) {
    const ret = new Worker(getStringFromWasm0(arg0, arg1));
    return ret;
}, arguments); }
export function __wbg_new_with_str_sequence_and_options_ea4ce88081790553() { return handleError(function (arg0, arg1) {
    const ret = new Blob(arg0, arg1);
    return ret;
}, arguments); }
export function __wbg_now_e7c6795a7f81e10f() { return logError(function (arg0) {
    const ret = arg0.now();
    return ret;
}, arguments); }
export function __wbg_observe_0bd2cd721b4e32da() { return logError(function (arg0, arg1) {
    arg0.observe(arg1);
}, arguments); }
export function __wbg_observe_1c390aab39e98a11() { return logError(function (arg0, arg1) {
    arg0.observe(arg1);
}, arguments); }
export function __wbg_observe_2ffc8a70dc1147d1() { return logError(function (arg0, arg1, arg2) {
    arg0.observe(arg1, arg2);
}, arguments); }
export function __wbg_of_027eb15371aac932() { return logError(function (arg0) {
    const ret = Array.of(arg0);
    return ret;
}, arguments); }
export function __wbg_of_e7ea0fcd535c1444() { return logError(function (arg0, arg1) {
    const ret = Array.of(arg0, arg1);
    return ret;
}, arguments); }
export function __wbg_offsetX_33cc94e6aa2a69cf() { return logError(function (arg0) {
    const ret = arg0.offsetX;
    return ret;
}, arguments); }
export function __wbg_offsetY_0d764c86f554a605() { return logError(function (arg0) {
    const ret = arg0.offsetY;
    return ret;
}, arguments); }
export function __wbg_performance_7e4e4494fdc9d07a() { return logError(function (arg0) {
    const ret = arg0.performance;
    return ret;
}, arguments); }
export function __wbg_persisted_2a67f0a292f7f102() { return logError(function (arg0) {
    const ret = arg0.persisted;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_play_3997a1be51d27925() { return logError(function (arg0) {
    arg0.play();
}, arguments); }
export function __wbg_pointerId_79742963a7afa662() { return logError(function (arg0) {
    const ret = arg0.pointerId;
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_pointerType_c9fa8bdb617406a5() { return logError(function (arg0, arg1) {
    const ret = arg1.pointerType;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_port1_3496d05bb44c8f4e() { return logError(function (arg0) {
    const ret = arg0.port1;
    return ret;
}, arguments); }
export function __wbg_port2_7bdd24b86c6fc95d() { return logError(function (arg0) {
    const ret = arg0.port2;
    return ret;
}, arguments); }
export function __wbg_postMessage_56704f0f0cc1999c() { return handleError(function (arg0, arg1) {
    arg0.postMessage(arg1);
}, arguments); }
export function __wbg_postMessage_bd2251942b5b5242() { return handleError(function (arg0, arg1, arg2) {
    arg0.postMessage(arg1, arg2);
}, arguments); }
export function __wbg_postTask_e2439afddcdfbb55() { return logError(function (arg0, arg1, arg2) {
    const ret = arg0.postTask(arg1, arg2);
    return ret;
}, arguments); }
export function __wbg_pressure_7f8a77640ff8cf66() { return logError(function (arg0) {
    const ret = arg0.pressure;
    return ret;
}, arguments); }
export function __wbg_preventDefault_cfb06b02e7406899() { return logError(function (arg0) {
    arg0.preventDefault();
}, arguments); }
export function __wbg_prototype_8e722a92fa7fa7ae() { return logError(function () {
    const ret = ResizeObserverEntry.prototype;
    return ret;
}, arguments); }
export function __wbg_queueMicrotask_1e8503a8a690f0a3() { return logError(function (arg0) {
    const ret = arg0.queueMicrotask;
    return ret;
}, arguments); }
export function __wbg_queueMicrotask_4a1a4d8dd332373b() { return logError(function (arg0) {
    queueMicrotask(arg0);
}, arguments); }
export function __wbg_queueMicrotask_dafde2da3ffcbaa1() { return logError(function (arg0, arg1) {
    arg0.queueMicrotask(arg1);
}, arguments); }
export function __wbg_removeEventListener_4e20bd5fac3de092() { return handleError(function (arg0, arg1, arg2, arg3) {
    arg0.removeEventListener(getStringFromWasm0(arg1, arg2), arg3);
}, arguments); }
export function __wbg_removeListener_5bad3b754268452a() { return handleError(function (arg0, arg1) {
    arg0.removeListener(arg1);
}, arguments); }
export function __wbg_removeProperty_24e2a492b137f2d7() { return handleError(function (arg0, arg1, arg2, arg3) {
    const ret = arg1.removeProperty(getStringFromWasm0(arg2, arg3));
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_repeat_f86675ce521ba584() { return logError(function (arg0) {
    const ret = arg0.repeat;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_requestAnimationFrame_9ba49d36a19ca83c() { return handleError(function (arg0, arg1) {
    const ret = arg0.requestAnimationFrame(arg1);
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_requestFullscreen_3f16e43f398ce624() { return logError(function (arg0) {
    const ret = arg0.requestFullscreen();
    return ret;
}, arguments); }
export function __wbg_requestFullscreen_93781fd09368f2da() { return logError(function (arg0) {
    const ret = arg0.requestFullscreen;
    return ret;
}, arguments); }
export function __wbg_requestIdleCallback_9a533647a3cd774f() { return logError(function (arg0) {
    const ret = arg0.requestIdleCallback;
    return ret;
}, arguments); }
export function __wbg_requestIdleCallback_accca4fa3cbdc651() { return handleError(function (arg0, arg1) {
    const ret = arg0.requestIdleCallback(arg1);
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_resolve_dbf78ab4942478b0() { return logError(function (arg0) {
    const ret = Promise.resolve(arg0);
    return ret;
}, arguments); }
export function __wbg_revokeObjectURL_52940372bc4245cf() { return handleError(function (arg0, arg1) {
    URL.revokeObjectURL(getStringFromWasm0(arg0, arg1));
}, arguments); }
export function __wbg_run_5d165842aa3f43db() { return logError(function (arg0, arg1, arg2) {
    try {
        var state0 = {a: arg1, b: arg2};
        var cb0 = () => {
            const a = state0.a;
            state0.a = 0;
            try {
                return wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___bool__true_(a, state0.b, );
            } finally {
                state0.a = a;
            }
        };
        const ret = arg0.run(cb0);
        _assertBoolean(ret);
        return ret;
    } finally {
        state0.a = 0;
    }
}, arguments); }
export function __wbg_scheduler_dfe8fec13ee211e7() { return logError(function (arg0) {
    const ret = arg0.scheduler;
    return ret;
}, arguments); }
export function __wbg_scheduler_ff2cc7a0c49a1152() { return logError(function (arg0) {
    const ret = arg0.scheduler;
    return ret;
}, arguments); }
export function __wbg_setAttribute_f75317b2b5cabfb4() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
    arg0.setAttribute(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
}, arguments); }
export function __wbg_setPointerCapture_49f83ce093912db8() { return handleError(function (arg0, arg1) {
    arg0.setPointerCapture(arg1);
}, arguments); }
export function __wbg_setProperty_3fe74e09d53acb0b() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
    arg0.setProperty(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
}, arguments); }
export function __wbg_setTimeout_01207b745d9585ca() { return handleError(function (arg0, arg1) {
    const ret = arg0.setTimeout(arg1);
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_setTimeout_9ef22b48643bd7de() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.setTimeout(arg1, arg2);
    _assertNum(ret);
    return ret;
}, arguments); }
export function __wbg_set_2793479888329cb6() { return handleError(function (arg0, arg1, arg2) {
    const ret = Reflect.set(arg0, arg1, arg2);
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_set_box_fc386a28d2eedbf8() { return logError(function (arg0, arg1) {
    arg0.box = __wbindgen_enum_ResizeObserverBoxOptions[arg1];
}, arguments); }
export function __wbg_set_onmessage_5e09c5c5df17fb8b() { return logError(function (arg0, arg1) {
    arg0.onmessage = arg1;
}, arguments); }
export function __wbg_set_type_609b0cea6429d7bb() { return logError(function (arg0, arg1, arg2) {
    arg0.type = getStringFromWasm0(arg1, arg2);
}, arguments); }
export function __wbg_shiftKey_6a84be2563ae8a55() { return logError(function (arg0) {
    const ret = arg0.shiftKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_shiftKey_a6ce93ef743d5834() { return logError(function (arg0) {
    const ret = arg0.shiftKey;
    _assertBoolean(ret);
    return ret;
}, arguments); }
export function __wbg_signal_fac908876f45725d() { return logError(function (arg0) {
    const ret = arg0.signal;
    return ret;
}, arguments); }
export function __wbg_stack_575c4e0918581b9c() { return logError(function (arg0, arg1) {
    const ret = arg1.stack;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_start_519d7e0585a678a1() { return logError(function (arg0) {
    arg0.start();
}, arguments); }
export function __wbg_static_accessor_CREATE_TASK_45d716e1f7bbe15f() { return logError(function () {
    const ret = typeof console === 'undefined' ? undefined : console?.createTask;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_static_accessor_GLOBAL_THIS_003ee833af9699fc() { return logError(function () {
    const ret = typeof globalThis === 'undefined' ? undefined : globalThis;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_static_accessor_GLOBAL_e4293fb22cbe77da() { return logError(function () {
    const ret = typeof global === 'undefined' ? undefined : global;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_static_accessor_SELF_53bb20457401453d() { return logError(function () {
    const ret = typeof self === 'undefined' ? undefined : self;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_static_accessor_WINDOW_b5e0810bfecb7feb() { return logError(function () {
    const ret = typeof window === 'undefined' ? undefined : window;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_style_f499e599ac70277f() { return logError(function (arg0) {
    const ret = arg0.style;
    return ret;
}, arguments); }
export function __wbg_then_e3f7f2d365708be8() { return logError(function (arg0, arg1) {
    const ret = arg0.then(arg1);
    return ret;
}, arguments); }
export function __wbg_unobserve_fff2444f7a490382() { return logError(function (arg0, arg1) {
    arg0.unobserve(arg1);
}, arguments); }
export function __wbg_userAgentData_0148e444c4b01dac() { return logError(function (arg0) {
    const ret = arg0.userAgentData;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_userAgent_a20b4771d027eeaa() { return handleError(function (arg0, arg1) {
    const ret = arg1.userAgent;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}, arguments); }
export function __wbg_visibilityState_b1951b0d978d7cf3() { return logError(function (arg0) {
    const ret = arg0.visibilityState;
    return (__wbindgen_enum_VisibilityState.indexOf(ret) + 1 || 3) - 1;
}, arguments); }
export function __wbg_warn_228ff2257384d295() { return logError(function (arg0) {
    console.warn(arg0);
}, arguments); }
export function __wbg_webkitExitFullscreen_f487871f11a8185e() { return logError(function (arg0) {
    arg0.webkitExitFullscreen();
}, arguments); }
export function __wbg_webkitFullscreenElement_764e8753a8a542d7() { return logError(function (arg0) {
    const ret = arg0.webkitFullscreenElement;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_webkitRequestFullscreen_c4ec4df7be373ffd() { return logError(function (arg0) {
    arg0.webkitRequestFullscreen();
}, arguments); }
export function __wbg_width_b81b030bc60498d5() { return logError(function (arg0) {
    const ret = arg0.width;
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000001() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 273, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___wasm_bindgen_921f6625e59f6a0d___JsValue______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000002() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 462, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___wasm_bindgen_921f6625e59f6a0d___JsValue__core_d941ad8722425d2e___result__Result_____wasm_bindgen_921f6625e59f6a0d___JsError___true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000003() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Array<any>"), NamedExternref("ResizeObserver")], shim_idx: 281, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___js_sys_4d6d9822b0e5dd46___Array__web_sys_5f0fd19232729467___features__gen_ResizeObserver__ResizeObserver______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000004() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Array<any>")], shim_idx: 274, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___js_sys_4d6d9822b0e5dd46___Array______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000005() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Event")], shim_idx: 280, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_Event__Event______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000006() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("FocusEvent")], shim_idx: 275, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_FocusEvent__FocusEvent______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000007() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("KeyboardEvent")], shim_idx: 278, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_KeyboardEvent__KeyboardEvent______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000008() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("PageTransitionEvent")], shim_idx: 279, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_PageTransitionEvent__PageTransitionEvent______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_0000000000000009() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("PointerEvent")], shim_idx: 277, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_PointerEvent__PointerEvent______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_000000000000000a() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("WheelEvent")], shim_idx: 276, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_WheelEvent__WheelEvent______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_000000000000000b() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 272, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke_______true_);
    return ret;
}, arguments); }
export function __wbindgen_generic_000000000000000c() { return logError(function (arg0) {
    // Cast intrinsic for `F64 -> Externref`.
    const ret = arg0;
    return ret;
}, arguments); }
export function __wbindgen_generic_000000000000000d() { return logError(function (arg0, arg1) {
    // Cast intrinsic for `Ref(String) -> Externref`.
    const ret = getStringFromWasm0(arg0, arg1);
    return ret;
}, arguments); }
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
}

//#endregion
function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke_______true_(arg0, arg1) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke_______true_(arg0, arg1);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___bool__true_(arg0, arg1) {
    _assertNum(arg0);
    _assertNum(arg1);
    const ret = wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___bool__true_(arg0, arg1);
    return ret !== 0;
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___wasm_bindgen_921f6625e59f6a0d___JsValue______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___wasm_bindgen_921f6625e59f6a0d___JsValue______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___js_sys_4d6d9822b0e5dd46___Array______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___js_sys_4d6d9822b0e5dd46___Array______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_Event__Event______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_Event__Event______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_FocusEvent__FocusEvent______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_FocusEvent__FocusEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_KeyboardEvent__KeyboardEvent______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_KeyboardEvent__KeyboardEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_PageTransitionEvent__PageTransitionEvent______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_PageTransitionEvent__PageTransitionEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_PointerEvent__PointerEvent______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_PointerEvent__PointerEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_WheelEvent__WheelEvent______true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___web_sys_5f0fd19232729467___features__gen_WheelEvent__WheelEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___wasm_bindgen_921f6625e59f6a0d___JsValue__core_d941ad8722425d2e___result__Result_____wasm_bindgen_921f6625e59f6a0d___JsError___true_(arg0, arg1, arg2) {
    _assertNum(arg0);
    _assertNum(arg1);
    const ret = wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___wasm_bindgen_921f6625e59f6a0d___JsValue__core_d941ad8722425d2e___result__Result_____wasm_bindgen_921f6625e59f6a0d___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___js_sys_4d6d9822b0e5dd46___Array__web_sys_5f0fd19232729467___features__gen_ResizeObserver__ResizeObserver______true_(arg0, arg1, arg2, arg3) {
    _assertNum(arg0);
    _assertNum(arg1);
    wasm.wasm_bindgen_921f6625e59f6a0d___convert__closures_____invoke___js_sys_4d6d9822b0e5dd46___Array__web_sys_5f0fd19232729467___features__gen_ResizeObserver__ResizeObserver______true_(arg0, arg1, arg2, arg3);
}


const __wbindgen_enum_ResizeObserverBoxOptions = ["border-box", "content-box", "device-pixel-content-box"];


const __wbindgen_enum_VisibilityState = ["hidden", "visible"];


//#region intrinsics
function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function _assertBoolean(n) {
    if (typeof(n) !== 'boolean') {
        throw new Error(`expected a boolean argument, found ${typeof(n)}`);
    }
}

function _assertNum(n) {
    if (typeof(n) !== 'number') throw new Error(`expected a number argument, found ${typeof(n)}`);
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

function debugString(val) {
    switch (typeof val) {
        // primitive types
        case 'number':
        case 'boolean':
        case 'undefined':
        return `${val}`;
        case 'string':
        return JSON.stringify(val);
        case 'bigint':
        return `${val}n`;
        case 'symbol':
        return val.description !== undefined
            ? `Symbol(${val.description})`
            : 'Symbol';
        case 'function':
        return typeof val.name === 'string' && val.name !== ''
            ? `Function(${val.name})`
            : 'Function';
        case 'object': {
            if (val === null) {
                return 'null';
            }
            // objects
            if (Array.isArray(val)) {
                return '[' + Array.from(val, debugString).join(', ') + ']';
            }
            // errors
            if (val instanceof Error) {
                return `${val.name}: ${val.message}\n${val.stack}`;
            }

            const toStringOutput = toString.call(val);
            // Test for built-in
            const className = /\[object ([^\]]+)\]/.exec(toStringOutput)?.[1];

            // Failed to match the standard '[object ClassName]'
            if (className === undefined) {
                return toStringOutput;
            }
            if (className === 'Object') {
                // we're a user defined class or Object
                // JSON.stringify avoids problems with cycles, and is generally much
                // easier than looping through ownProperties of `val`.
                try {
                    return 'Object(' + JSON.stringify(val) + ')';
                } catch (_) {
                    return 'Object';
                }
            }
            // TODO we could test for more things here, like `Set`s and `Map`s.
            return className;
        }
        // Per MDN: 'This list of values is exhaustive.'
        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description
    }
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function logError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        let error = (function () {
            try {
                return e instanceof Error ? `${e.message}\n\nStack:\n${e.stack}` : e.toString();
            } catch(_) {
                return "<failed to stringify thrown value>";
            }
        }());
        console.error("wasm-bindgen: imported JS function that was not marked as `catch` threw an error:", error);
        throw e;
    }
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (typeof(arg) !== 'string') throw new Error(`expected a string argument, found ${typeof(arg)}`);
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);
        if (ret.read !== arg.length) throw new Error('failed to pass whole string');
        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;


//#endregion

//#region wasm loading

let wasm;
export function __wbg_set_wasm(val) {
    wasm = val;
}

//#endregion

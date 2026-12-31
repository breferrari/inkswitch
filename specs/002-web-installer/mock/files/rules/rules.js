/**
 * A firmware as it will be in its slot.
 */
export class After {
    static __wrap(ptr) {
        const obj = Object.create(After.prototype);
        obj.__wbg_ptr = ptr;
        AfterFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    static __unwrap(jsValue) {
        if (!(jsValue instanceof After)) {
            return 0;
        }
        return jsValue.__destroy_into_raw();
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        AfterFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_after_free(ptr, 0);
    }
    /**
     * `new`, `stays`, or `moves` from the other slot.
     * @returns {string}
     */
    get comes() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_after_comes(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Whether it carries a hash of itself.
     * @returns {boolean}
     */
    get has_hash() {
        const ret = wasm.__wbg_get_after_has_hash(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether it leaves a slot alone that is marked as read-only: `yes`, `no` or `unknown`.
     * @returns {string}
     */
    get keeps() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_after_keeps(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Its name in the menu.
     * @returns {string | undefined}
     */
    get name() {
        const ret = wasm.__wbg_get_after_name(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * A later version that was seen, or that is on the reader now.
     * @returns {string | undefined}
     */
    get older_than() {
        const ret = wasm.__wbg_get_after_older_than(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * `reader` or `emulator`: this very file was seen to work there. `version-reader` or `version-emulator`: another file of this
     * version was. `newer` than what was seen, `never` seen, or `unknown` if it does not say what it is.
     * @returns {string}
     */
    get tried() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_after_tried(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * What its own update does. `None` is not known.
     * @returns {string | undefined}
     */
    get update() {
        const ret = wasm.__wbg_get_after_update(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * The version that it says.
     * @returns {string | undefined}
     */
    get version() {
        const ret = wasm.__wbg_get_after_version(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * `new`, `stays`, or `moves` from the other slot.
     * @param {string} arg0
     */
    set comes(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_comes(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether it carries a hash of itself.
     * @param {boolean} arg0
     */
    set has_hash(arg0) {
        wasm.__wbg_set_after_has_hash(this.__wbg_ptr, arg0);
    }
    /**
     * Whether it leaves a slot alone that is marked as read-only: `yes`, `no` or `unknown`.
     * @param {string} arg0
     */
    set keeps(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_keeps(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Its name in the menu.
     * @param {string | null} [arg0]
     */
    set name(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_name(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * A later version that was seen, or that is on the reader now.
     * @param {string | null} [arg0]
     */
    set older_than(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_older_than(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * `reader` or `emulator`: this very file was seen to work there. `version-reader` or `version-emulator`: another file of this
     * version was. `newer` than what was seen, `never` seen, or `unknown` if it does not say what it is.
     * @param {string} arg0
     */
    set tried(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_tried(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What its own update does. `None` is not known.
     * @param {string | null} [arg0]
     */
    set update(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_update(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The version that it says.
     * @param {string | null} [arg0]
     */
    set version(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_after_version(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) After.prototype[Symbol.dispose] = After.prototype.free;

/**
 * A new backup of the reader that was checked. It asks the chip for the reader's address, which no other object does. The address goes
 * into the description and nowhere else.
 */
export class Backup {
    static __wrap(ptr) {
        const obj = Object.create(Backup.prototype);
        obj.__wbg_ptr = ptr;
        BackupFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        BackupFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_backup_free(ptr, 0);
    }
    /**
     * The answer to it, or nothing if the chip gave none.
     * @param {Uint8Array | number[] | null} [bytes]
     */
    answer(bytes) {
        var ptr0 = isLikeNone(bytes) ? 0 : passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.backup_answer(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The text of the description, if these bytes are what the chip has. `chip_md5` is the chip's own, of its whole flash.
     *
     * # Errors
     * Says why this is no backup.
     * @param {Uint8Array | number[]} flash
     * @param {string} chip_md5
     * @returns {string}
     */
    description(flash, chip_md5) {
        let deferred4_0;
        let deferred4_1;
        try {
            let ptr0, len0, ptr1, len1;
            try {
                ptr0 = passArray8ToWasm0(flash, wasm.__wbindgen_malloc);
                len0 = WASM_VECTOR_LEN;
                ptr1 = passStringToWasm0(chip_md5, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
                len1 = WASM_VECTOR_LEN;
            } catch (e) {
                if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
                if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
                throw e;
            }
            const ret = wasm.backup_description(this.__wbg_ptr, ptr0, len0, ptr1, len1);
            var ptr3 = ret[0];
            var len3 = ret[1];
            if (ret[3]) {
                ptr3 = 0; len3 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred4_0 = ptr3;
            deferred4_1 = len3;
            return getStringFromWasm0(ptr3, len3);
        } finally {
            wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
        }
    }
    /**
     * The next question, as in [`crate::Check`].
     * @returns {Question | undefined}
     */
    next() {
        const ret = wasm.backup_next(this.__wbg_ptr);
        return ret === 0 ? undefined : Question.__wrap(ret);
    }
    /**
     * How many bytes the reader's flash has. All of them are the backup.
     * @returns {number}
     */
    get size() {
        const ret = wasm.backup_size(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Whether a file is the backup that this text describes. Gives its MD5, by which the reader's chip can say whether it still has the
     * same.
     *
     * # Errors
     * Says why not.
     * @param {Uint8Array | number[]} flash
     * @param {string} description
     * @returns {string}
     */
    static whole(flash, description) {
        let deferred4_0;
        let deferred4_1;
        try {
            let ptr0, len0, ptr1, len1;
            try {
                ptr0 = passArray8ToWasm0(flash, wasm.__wbindgen_malloc);
                len0 = WASM_VECTOR_LEN;
                ptr1 = passStringToWasm0(description, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
                len1 = WASM_VECTOR_LEN;
            } catch (e) {
                if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
                if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
                throw e;
            }
            const ret = wasm.backup_whole(ptr0, len0, ptr1, len1);
            var ptr3 = ret[0];
            var len3 = ret[1];
            if (ret[3]) {
                ptr3 = 0; len3 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred4_0 = ptr3;
            deferred4_1 = len3;
            return getStringFromWasm0(ptr3, len3);
        } finally {
            wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
        }
    }
}
if (Symbol.dispose) Backup.prototype[Symbol.dispose] = Backup.prototype.free;

/**
 * Looks at one reader, for the model that the owner picked.
 */
export class Check {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        CheckFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_check_free(ptr, 0);
    }
    /**
     * The answer to the last question, or nothing if the chip gave none. One of another length counts as none.
     * @param {Uint8Array | number[] | null} [bytes]
     */
    answer(bytes) {
        var ptr0 = isLikeNone(bytes) ? 0 : passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.check_answer(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Begins a backup of this reader, once its slots were compared with the releases, nothing stands against it but a firmware for another
     * model, and its revision is known. `tool` is what reads it and compares it with the chip, with its
     * version, and `date` the day as `2027-01-31`.
     * @param {string} tool
     * @param {string} date
     * @returns {Backup | undefined}
     */
    backup(tool, date) {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(tool, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(date, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.check_backup(this.__wbg_ptr, ptr0, len0, ptr1, len1);
        return ret === 0 ? undefined : Backup.__wrap(ret);
    }
    /**
     * Whether a backup could go back to this reader, also if its loader or its table is damaged.
     * @returns {boolean}
     */
    can_restore() {
        const ret = wasm.check_can_restore(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Compares what is in the slots with the releases. A firmware that was made for another model then stands against this reader, in
     * [`Check::found`]. Lists that did not come say nothing. Without this call there is no
     * [`Check::backup`].
     * @param {Lists} lists
     */
    compare(lists) {
        _assertClass(lists, Lists);
        wasm.check_compare(this.__wbg_ptr, lists.__wbg_ptr);
    }
    /**
     * Looks at a file that the owner gives for this reader.
     * @param {Uint8Array | number[]} bytes
     * @returns {File}
     */
    file(bytes) {
        const ptr0 = passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.check_file(this.__wbg_ptr, ptr0, len0);
        return File.__wrap(ret);
    }
    /**
     * What was found. `None` while there is a question.
     * @returns {Found | undefined}
     */
    found() {
        const ret = wasm.check_found(this.__wbg_ptr);
        return ret === 0 ? undefined : Found.__wrap(ret);
    }
    /**
     * Goes on to what is in the slots: there are questions again, and at the end an [`Check::overview`]. Nothing follows if
     * something stands against this reader.
     */
    look_closer() {
        wasm.check_look_closer(this.__wbg_ptr);
    }
    /**
     * `brand` and `name` are those of a model that works.
     *
     * # Errors
     * For any other model: there is nothing to compare its reader with.
     * @param {string} brand
     * @param {string} name
     */
    constructor(brand, name) {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(brand, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.check_new(ptr0, len0, ptr1, len1);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        CheckFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * The next question. `None` once all is known: then there is a [`Check::found`].
     * @returns {Question | undefined}
     */
    next() {
        const ret = wasm.check_next(this.__wbg_ptr);
        return ret === 0 ? undefined : Question.__wrap(ret);
    }
    /**
     * What is in the slots. `None` while there is a question.
     * @returns {Overview | undefined}
     */
    overview() {
        const ret = wasm.check_overview(this.__wbg_ptr);
        return ret === 0 ? undefined : Overview.__wrap(ret);
    }
    /**
     * What a backup, given as its two files, would bring to this reader.
     *
     * # Errors
     * Says why it cannot go there.
     * @param {Uint8Array | number[]} flash
     * @param {string} description
     * @returns {Plan}
     */
    restore(flash, description) {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passArray8ToWasm0(flash, wasm.__wbindgen_malloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(description, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.check_restore(this.__wbg_ptr, ptr0, len0, ptr1, len1);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return Plan.__wrap(ret[0]);
    }
    /**
     * What a set-up would leave on this reader. `flash` and `description` are the backup that was just made of it, `loader` and
     * `menu` are inkswitch's own two images. The names in `choices` are those that the owner saw.
     *
     * # Errors
     * Says why it cannot be set up so.
     * @param {Uint8Array | number[]} flash
     * @param {string} description
     * @param {Uint8Array | number[]} loader
     * @param {Uint8Array | number[]} menu
     * @param {Choices} choices
     * @returns {Plan}
     */
    set_up(flash, description, loader, menu, choices) {
        _assertClass(choices, Choices);
        let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
        try {
            ptr0 = passArray8ToWasm0(flash, wasm.__wbindgen_malloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(description, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
            ptr2 = passArray8ToWasm0(loader, wasm.__wbindgen_malloc);
            len2 = WASM_VECTOR_LEN;
            ptr3 = passArray8ToWasm0(menu, wasm.__wbindgen_malloc);
            len3 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
            if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.check_set_up(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3, choices.__wbg_ptr);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return Plan.__wrap(ret[0]);
    }
    /**
     * The same for one that is too long to be read at all. `None` if it is not.
     * @param {number} bytes
     * @returns {File | undefined}
     */
    too_long(bytes) {
        const ret = wasm.check_too_long(this.__wbg_ptr, bytes);
        return ret === 0 ? undefined : File.__wrap(ret);
    }
}
if (Symbol.dispose) Check.prototype[Symbol.dispose] = Check.prototype.free;

/**
 * For each slot a file, or what is there. The names are asked for once the files are known.
 */
export class Choices {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ChoicesFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_choices_free(ptr, 0);
    }
    /**
     * Takes the names of the owner. Gives why they do not go, or nothing.
     * @param {Check} check
     * @param {string} first
     * @param {string} second
     * @returns {string | undefined}
     */
    call(check, first, second) {
        _assertClass(check, Check);
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(first, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(second, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.choices_call(this.__wbg_ptr, check.__wbg_ptr, ptr0, len0, ptr1, len1);
        let v3;
        if (ret[0] !== 0) {
            v3 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v3;
    }
    /**
     * Without a file the slot keeps what it has. One that was refused counts as none.
     * @param {File | null} [first]
     * @param {File | null} [second]
     */
    constructor(first, second) {
        let ptr0 = 0, ptr1 = 0;
        try {
            if (!isLikeNone(first)) {
                _assertClass(first, File);
                ptr0 = first.__destroy_into_raw();
            }
            if (!isLikeNone(second)) {
                _assertClass(second, File);
                ptr1 = second.__destroy_into_raw();
            }
        } catch (e) {
            if (ptr1) wasm.__wbg_file_free(ptr1, 1);
            if (ptr0) wasm.__wbg_file_free(ptr0, 1);
            throw e;
        }
        const ret = wasm.choices_new(ptr0, ptr1);
        this.__wbg_ptr = ret;
        ChoicesFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * A name for each slot that the owner can change. Empty where the firmware does not say one, or where there is none.
     * @param {Check} check
     * @returns {string[]}
     */
    suggested(check) {
        _assertClass(check, Check);
        const ret = wasm.choices_suggested(this.__wbg_ptr, check.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
}
if (Symbol.dispose) Choices.prototype[Symbol.dispose] = Choices.prototype.free;

/**
 * What a cut in some of the writes leaves.
 */
export class Cut {
    static __wrap(ptr) {
        const obj = Object.create(Cut.prototype);
        obj.__wbg_ptr = ptr;
        CutFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    static __unwrap(jsValue) {
        if (!(jsValue instanceof Cut)) {
            return 0;
        }
        return jsValue.__destroy_into_raw();
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        CutFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_cut_free(ptr, 0);
    }
    /**
     * Whether this firmware was tried with inkswitch and not seen to work.
     * @returns {boolean}
     */
    get doubtful() {
        const ret = wasm.__wbg_get_cut_doubtful(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * The first of these writes, from 1 on.
     * @returns {number}
     */
    get from() {
        const ret = wasm.__wbg_get_cut_from(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Its name, if it says one.
     * @returns {string | undefined}
     */
    get name() {
        const ret = wasm.__wbg_get_cut_name(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Whether nothing starts, because the loader or the table is written.
     * @returns {boolean}
     */
    get nothing() {
        const ret = wasm.__wbg_get_cut_nothing(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * The slot, 0 or 1, of the firmware that starts then.
     * @returns {number}
     */
    get slot() {
        const ret = wasm.__wbg_get_cut_slot(this.__wbg_ptr);
        return ret;
    }
    /**
     * `runs`: the one that starts now. `before`: it started before that one. `unnamed`: nothing says that it ever ran here. `copied`:
     * the one that starts now, in its new place. `new`: it comes with this and never started here.
     * @returns {string}
     */
    get standing() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_cut_standing(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The last one.
     * @returns {number}
     */
    get to() {
        const ret = wasm.__wbg_get_cut_to(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Whether this firmware was tried with inkswitch and not seen to work.
     * @param {boolean} arg0
     */
    set doubtful(arg0) {
        wasm.__wbg_set_cut_doubtful(this.__wbg_ptr, arg0);
    }
    /**
     * The first of these writes, from 1 on.
     * @param {number} arg0
     */
    set from(arg0) {
        wasm.__wbg_set_cut_from(this.__wbg_ptr, arg0);
    }
    /**
     * Its name, if it says one.
     * @param {string | null} [arg0]
     */
    set name(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_cut_name(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether nothing starts, because the loader or the table is written.
     * @param {boolean} arg0
     */
    set nothing(arg0) {
        wasm.__wbg_set_cut_nothing(this.__wbg_ptr, arg0);
    }
    /**
     * The slot, 0 or 1, of the firmware that starts then.
     * @param {number} arg0
     */
    set slot(arg0) {
        wasm.__wbg_set_cut_slot(this.__wbg_ptr, arg0);
    }
    /**
     * `runs`: the one that starts now. `before`: it started before that one. `unnamed`: nothing says that it ever ran here. `copied`:
     * the one that starts now, in its new place. `new`: it comes with this and never started here.
     * @param {string} arg0
     */
    set standing(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_cut_standing(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The last one.
     * @param {number} arg0
     */
    set to(arg0) {
        wasm.__wbg_set_cut_to(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) Cut.prototype[Symbol.dispose] = Cut.prototype.free;

/**
 * A question that tells a reader from another one.
 */
export class Doubt {
    static __wrap(ptr) {
        const obj = Object.create(Doubt.prototype);
        obj.__wbg_ptr = ptr;
        DoubtFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    static __unwrap(jsValue) {
        if (!(jsValue instanceof Doubt)) {
            return 0;
        }
        return jsValue.__destroy_into_raw();
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        DoubtFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_doubt_free(ptr, 0);
    }
    /**
     * The other model of the same brand.
     * @returns {string}
     */
    get model() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_doubt_model(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The question.
     * @returns {string}
     */
    get text() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_doubt_text(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The other model of the same brand.
     * @param {string} arg0
     */
    set model(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_doubt_model(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The question.
     * @param {string} arg0
     */
    set text(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_doubt_text(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Doubt.prototype[Symbol.dispose] = Doubt.prototype.free;

/**
 * What a picked file is, or why it is not taken. [`crate::Check`] makes it, because that knows the reader.
 */
export class File {
    static __wrap(ptr) {
        const obj = Object.create(File.prototype);
        obj.__wbg_ptr = ptr;
        FileFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        FileFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_file_free(ptr, 0);
    }
    /**
     * The same once more, for what takes one: the page keeps its own.
     * @returns {File}
     */
    copy() {
        const ret = wasm.file_copy(this.__wbg_ptr);
        return File.__wrap(ret);
    }
    /**
     * Whether the firmware was taken out of a file with a loader and a table, which are not used.
     * @returns {boolean}
     */
    get from_package() {
        const ret = wasm.__wbg_get_file_from_package(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether the firmware carries a hash of itself. Without one, some damage would not be seen.
     * @returns {boolean}
     */
    get has_hash() {
        const ret = wasm.__wbg_get_file_has_hash(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * What the firmware in it calls itself. Somebody else wrote it.
     * @returns {string | undefined}
     */
    get name() {
        const ret = wasm.__wbg_get_file_name(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Why it is not taken.
     * @returns {string | undefined}
     */
    get refusal() {
        const ret = wasm.__wbg_get_file_refusal(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * The SHA-256 of the file.
     * @returns {Uint8Array | undefined}
     */
    get sha256() {
        const ret = wasm.__wbg_get_file_sha256(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Its version, in the same way.
     * @returns {string | undefined}
     */
    get version() {
        const ret = wasm.__wbg_get_file_version(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Whether the firmware was taken out of a file with a loader and a table, which are not used.
     * @param {boolean} arg0
     */
    set from_package(arg0) {
        wasm.__wbg_set_file_from_package(this.__wbg_ptr, arg0);
    }
    /**
     * Whether the firmware carries a hash of itself. Without one, some damage would not be seen.
     * @param {boolean} arg0
     */
    set has_hash(arg0) {
        wasm.__wbg_set_file_has_hash(this.__wbg_ptr, arg0);
    }
    /**
     * What the firmware in it calls itself. Somebody else wrote it.
     * @param {string | null} [arg0]
     */
    set name(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_file_name(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Why it is not taken.
     * @param {string | null} [arg0]
     */
    set refusal(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_file_refusal(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The SHA-256 of the file.
     * @param {Uint8Array | number[] | null} [arg0]
     */
    set sha256(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passArray8ToWasm0(arg0, wasm.__wbindgen_malloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_file_sha256(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Its version, in the same way.
     * @param {string | null} [arg0]
     */
    set version(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_file_version(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) File.prototype[Symbol.dispose] = File.prototype.free;

/**
 * A firmware that an owner can choose by name.
 */
export class Firmware {
    static __wrap(ptr) {
        const obj = Object.create(Firmware.prototype);
        obj.__wbg_ptr = ptr;
        FirmwareFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        FirmwareFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_firmware_free(ptr, 0);
    }
    /**
     * What the boot menu will call it.
     * @returns {string}
     */
    get name() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_firmware_name(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Whether it is a build of the night and not a release.
     * @returns {boolean}
     */
    get nightly() {
        const ret = wasm.__wbg_get_firmware_nightly(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * The address of its project.
     * @returns {string}
     */
    get project() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_firmware_project(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The versions that were seen under inkswitch, as the data has them.
     * @returns {string[]}
     */
    get seen() {
        const ret = wasm.__wbg_get_firmware_seen(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * What the boot menu will call it.
     * @param {string} arg0
     */
    set name(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_firmware_name(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether it is a build of the night and not a release.
     * @param {boolean} arg0
     */
    set nightly(arg0) {
        wasm.__wbg_set_firmware_nightly(this.__wbg_ptr, arg0);
    }
    /**
     * The address of its project.
     * @param {string} arg0
     */
    set project(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_firmware_project(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The versions that were seen under inkswitch, as the data has them.
     * @param {string[]} arg0
     */
    set seen(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_firmware_seen(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Firmware.prototype[Symbol.dispose] = Firmware.prototype.free;

/**
 * What is on the reader, and whether the page may go on with it.
 */
export class Found {
    static __wrap(ptr) {
        const obj = Object.create(Found.prototype);
        obj.__wbg_ptr = ptr;
        FoundFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        FoundFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_found_free(ptr, 0);
    }
    /**
     * `absent`, `whole` or `partial`, once that can be told.
     * @returns {string | undefined}
     */
    get inkswitch() {
        const ret = wasm.__wbg_get_found_inkswitch(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * What the owner should know, and what stops nothing.
     * @returns {string[]}
     */
    get notes() {
        const ret = wasm.__wbg_get_found_notes(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Each reason, in the words of the rules.
     * @returns {string[]}
     */
    get reasons() {
        const ret = wasm.__wbg_get_found_reasons(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Nothing if the page may go on. Else what stands against it: `no-answer`, `locked`, `lock-unread`, `newer`, `other-reader`,
     * `damaged` or `other-model`.
     * @returns {string | undefined}
     */
    get stop() {
        const ret = wasm.__wbg_get_found_stop(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * `absent`, `whole` or `partial`, once that can be told.
     * @param {string | null} [arg0]
     */
    set inkswitch(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_found_inkswitch(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What the owner should know, and what stops nothing.
     * @param {string[]} arg0
     */
    set notes(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_found_notes(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Each reason, in the words of the rules.
     * @param {string[]} arg0
     */
    set reasons(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_found_reasons(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Nothing if the page may go on. Else what stands against it: `no-answer`, `locked`, `lock-unread`, `newer`, `other-reader`,
     * `damaged` or `other-model`.
     * @param {string | null} [arg0]
     */
    set stop(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_found_stop(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Found.prototype[Symbol.dispose] = Found.prototype.free;

/**
 * What is in one slot.
 */
export class Holding {
    static __wrap(ptr) {
        const obj = Object.create(Holding.prototype);
        obj.__wbg_ptr = ptr;
        HoldingFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    static __unwrap(jsValue) {
        if (!(jsValue instanceof Holding)) {
            return 0;
        }
        return jsValue.__destroy_into_raw();
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        HoldingFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_holding_free(ptr, 0);
    }
    /**
     * Why it cannot be kept, if it cannot.
     * @returns {string | undefined}
     */
    get cannot_stay() {
        const ret = wasm.__wbg_get_holding_cannot_stay(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * That it was built for another model, if a mark in it says so.
     * @returns {string | undefined}
     */
    get for_another() {
        const ret = wasm.__wbg_get_holding_for_another(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * `nothing`, `whole`, `damaged` or `unread`.
     * @returns {string}
     */
    get holds() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_holding_holds(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * What the firmware is called, if it says so. Somebody else wrote it.
     * @returns {string | undefined}
     */
    get name() {
        const ret = wasm.__wbg_get_holding_name(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Whether that update is on trial, so that a restart may undo it.
     * @returns {boolean}
     */
    get on_trial() {
        const ret = wasm.__wbg_get_holding_on_trial(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * The SHA-256 of a whole firmware. It stays in the page.
     * @returns {Uint8Array | undefined}
     */
    get sha256() {
        const ret = wasm.__wbg_get_holding_sha256(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Whether it starts, or stands first in the boot menu.
     * @returns {boolean}
     */
    get starts() {
        const ret = wasm.__wbg_get_holding_starts(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * What there is to say of an update in it.
     * @returns {string | undefined}
     */
    get update() {
        const ret = wasm.__wbg_get_holding_update(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Its version, in the same way.
     * @returns {string | undefined}
     */
    get version() {
        const ret = wasm.__wbg_get_holding_version(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Why it cannot be kept, if it cannot.
     * @param {string | null} [arg0]
     */
    set cannot_stay(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_cannot_stay(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * That it was built for another model, if a mark in it says so.
     * @param {string | null} [arg0]
     */
    set for_another(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_for_another(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * `nothing`, `whole`, `damaged` or `unread`.
     * @param {string} arg0
     */
    set holds(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_holds(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What the firmware is called, if it says so. Somebody else wrote it.
     * @param {string | null} [arg0]
     */
    set name(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_name(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether that update is on trial, so that a restart may undo it.
     * @param {boolean} arg0
     */
    set on_trial(arg0) {
        wasm.__wbg_set_holding_on_trial(this.__wbg_ptr, arg0);
    }
    /**
     * The SHA-256 of a whole firmware. It stays in the page.
     * @param {Uint8Array | number[] | null} [arg0]
     */
    set sha256(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passArray8ToWasm0(arg0, wasm.__wbindgen_malloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_sha256(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether it starts, or stands first in the boot menu.
     * @param {boolean} arg0
     */
    set starts(arg0) {
        wasm.__wbg_set_holding_starts(this.__wbg_ptr, arg0);
    }
    /**
     * What there is to say of an update in it.
     * @param {string | null} [arg0]
     */
    set update(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_update(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Its version, in the same way.
     * @param {string | null} [arg0]
     */
    set version(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_holding_version(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Holding.prototype[Symbol.dispose] = Holding.prototype.free;

/**
 * The lists of releases, as the page got them. For one picked model.
 */
export class Lists {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ListsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_lists_free(ptr, 0);
    }
    /**
     * Takes one file of a release. `digest` is GitHub's, such as `sha256:` and 64 digits. A file without one tells nothing
     * and is left out.
     * @param {string} repository
     * @param {string} release
     * @param {string} name
     * @param {number} size
     * @param {string} digest
     */
    add(repository, release, name, size, digest) {
        const val5 = +size;
        let ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3;
        try {
            ptr0 = passStringToWasm0(repository, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(release, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
            ptr2 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len2 = WASM_VECTOR_LEN;
            ptr3 = passStringToWasm0(digest, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len3 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr3) { wasm.__wbindgen_free(ptr3, len3 * 1, 1); }
            if (ptr2) { wasm.__wbindgen_free(ptr2, len2 * 1, 1); }
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        wasm.lists_add(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2, val5, ptr3, len3);
    }
    /**
     * Says that the list of this repository came. Its files follow, if there are any.
     * @param {string} repository
     */
    came(repository) {
        const ptr0 = passStringToWasm0(repository, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.lists_came(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What the project's list says of a file that is given as this firmware: `same`, `another`, `no-list` or `no-answer`.
     * @param {string} name
     * @param {File} file
     * @returns {string | undefined}
     */
    compare(name, file) {
        _assertClass(file, File);
        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.lists_compare(this.__wbg_ptr, ptr0, len0, file.__wbg_ptr);
        let v2;
        if (ret[0] !== 0) {
            v2 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v2;
    }
    /**
     * The name of the file with this SHA-256, if it was released for another model than the picked one.
     * @param {Uint8Array | number[]} sha256
     * @returns {string | undefined}
     */
    for_another(sha256) {
        const ptr0 = passArray8ToWasm0(sha256, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.lists_for_another(this.__wbg_ptr, ptr0, len0);
        let v2;
        if (ret[0] !== 0) {
            v2 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v2;
    }
    /**
     * Whether the project of this firmware has a list that a page can read.
     * @param {string} name
     * @returns {boolean}
     */
    has_list(name) {
        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.lists_has_list(this.__wbg_ptr, ptr0, len0);
        return ret !== 0;
    }
    /**
     * Whether the file calls itself by the name of a known firmware that is not this one.
     * @param {string} name
     * @param {File} file
     * @returns {boolean}
     */
    is_another(name, file) {
        _assertClass(file, File);
        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.lists_is_another(this.__wbg_ptr, ptr0, len0, file.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * The names of the firmwares that there are for this model, in the order of the data.
     * @returns {string[]}
     */
    names() {
        const ret = wasm.lists_names(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Without a file yet.
     *
     * # Errors
     * If the data does not fit. A test holds that it does.
     * @param {string} brand
     * @param {string} name
     */
    constructor(brand, name) {
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(brand, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }
            throw e;
        }
        const ret = wasm.lists_new(ptr0, len0, ptr1, len1);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        ListsFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * What there is of each firmware, in the order of the data: the current version, the one before it, and the build of the night.
     * Without its list there is the current one alone, and no version is said.
     * @returns {Offer[]}
     */
    offers() {
        const ret = wasm.lists_offers(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * The page of its project where an owner finds it.
     * @param {string} name
     * @returns {string | undefined}
     */
    page(name) {
        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.lists_page(this.__wbg_ptr, ptr0, len0);
        let v2;
        if (ret[0] !== 0) {
            v2 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v2;
    }
    /**
     * The repositories whose releases to ask GitHub for: those whose list did not come yet.
     * @returns {string[]}
     */
    wanted() {
        const ret = wasm.lists_wanted(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * The firmware that this file is. `None` if no list has it, and for one without a list if it was never tried here.
     * @param {File} file
     * @returns {Whose | undefined}
     */
    whose(file) {
        _assertClass(file, File);
        const ret = wasm.lists_whose(this.__wbg_ptr, file.__wbg_ptr);
        return ret === 0 ? undefined : Whose.__wrap(ret);
    }
}
if (Symbol.dispose) Lists.prototype[Symbol.dispose] = Lists.prototype.free;

/**
 * A reader that an owner can pick, or see.
 */
export class Model {
    static __wrap(ptr) {
        const obj = Object.create(Model.prototype);
        obj.__wbg_ptr = ptr;
        ModelFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ModelFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_model_free(ptr, 0);
    }
    /**
     * Who makes it.
     * @returns {string}
     */
    get brand() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_model_brand(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Its name, without the brand.
     * @returns {string}
     */
    get name() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_model_name(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * What the owner has to answer, because no check tells the readers apart.
     * @returns {Doubt[]}
     */
    get questions() {
        const ret = wasm.__wbg_get_model_questions(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Why not, if it does not.
     * @returns {string | undefined}
     */
    get why_not() {
        const ret = wasm.__wbg_get_model_why_not(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Whether inkswitch works on it.
     * @returns {boolean}
     */
    get works() {
        const ret = wasm.__wbg_get_model_works(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Who makes it.
     * @param {string} arg0
     */
    set brand(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_model_brand(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Its name, without the brand.
     * @param {string} arg0
     */
    set name(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_model_name(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What the owner has to answer, because no check tells the readers apart.
     * @param {Doubt[]} arg0
     */
    set questions(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_model_questions(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Why not, if it does not.
     * @param {string | null} [arg0]
     */
    set why_not(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_model_why_not(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether inkswitch works on it.
     * @param {boolean} arg0
     */
    set works(arg0) {
        wasm.__wbg_set_model_works(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) Model.prototype[Symbol.dispose] = Model.prototype.free;

/**
 * One version of a firmware that an owner can choose.
 */
export class Offer {
    static __wrap(ptr) {
        const obj = Object.create(Offer.prototype);
        obj.__wbg_ptr = ptr;
        OfferFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        OfferFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_offer_free(ptr, 0);
    }
    /**
     * Where the file is. `None` without a list, or if its name is not a plain one.
     * @returns {string | undefined}
     */
    get address() {
        const ret = wasm.__wbg_get_offer_address(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * The name of the firmware, as the boot menu will call it.
     * @returns {string}
     */
    get firmware() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_offer_firmware(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Its length.
     * @returns {number | undefined}
     */
    get size() {
        const ret = wasm.__wbg_get_offer_size(this.__wbg_ptr);
        return ret[0] === 0 ? undefined : ret[1];
    }
    /**
     * The firmware under which it is offered: for a build of the night that of its release, and else its own.
     * @returns {string}
     */
    get under() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_offer_under(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Its version, as the project calls the release. `None` if no list says it.
     * @returns {string | undefined}
     */
    get version() {
        const ret = wasm.__wbg_get_offer_version(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Which one it is: `current`, `previous` or `nightly`.
     * @returns {string}
     */
    get which() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_offer_which(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Whether this is the file with this SHA-256.
     * @param {Uint8Array | number[]} sha256
     * @returns {boolean}
     */
    is(sha256) {
        const ptr0 = passArray8ToWasm0(sha256, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.offer_is(this.__wbg_ptr, ptr0, len0);
        return ret !== 0;
    }
    /**
     * Where the file is. `None` without a list, or if its name is not a plain one.
     * @param {string | null} [arg0]
     */
    set address(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_offer_address(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The name of the firmware, as the boot menu will call it.
     * @param {string} arg0
     */
    set firmware(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_offer_firmware(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Its length.
     * @param {number | null} [arg0]
     */
    set size(arg0) {
        wasm.__wbg_set_offer_size(this.__wbg_ptr, !isLikeNone(arg0), isLikeNone(arg0) ? 0 : arg0);
    }
    /**
     * The firmware under which it is offered: for a build of the night that of its release, and else its own.
     * @param {string} arg0
     */
    set under(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_offer_under(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Its version, as the project calls the release. `None` if no list says it.
     * @param {string | null} [arg0]
     */
    set version(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_offer_version(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Which one it is: `current`, `previous` or `nightly`.
     * @param {string} arg0
     */
    set which(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_offer_which(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Offer.prototype[Symbol.dispose] = Offer.prototype.free;

/**
 * What is on a reader.
 */
export class Overview {
    static __wrap(ptr) {
        const obj = Object.create(Overview.prototype);
        obj.__wbg_ptr = ptr;
        OverviewFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        OverviewFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_overview_free(ptr, 0);
    }
    /**
     * Why no other firmware can be put on this reader now, if there is a reason in its slots.
     * @returns {string | undefined}
     */
    get against() {
        const ret = wasm.__wbg_get_overview_against(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * All parts of the flash, in the same order, the slots too.
     * @returns {Place[]}
     */
    get places() {
        const ret = wasm.__wbg_get_overview_places(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * The slots, in the order of the table.
     * @returns {Holding[]}
     */
    get slots() {
        const ret = wasm.__wbg_get_overview_slots(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Why no other firmware can be put on this reader now, if there is a reason in its slots.
     * @param {string | null} [arg0]
     */
    set against(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_overview_against(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * All parts of the flash, in the same order, the slots too.
     * @param {Place[]} arg0
     */
    set places(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_overview_places(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The slots, in the order of the table.
     * @param {Holding[]} arg0
     */
    set slots(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_overview_slots(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Overview.prototype[Symbol.dispose] = Overview.prototype.free;

/**
 * A part of the flash.
 */
export class Place {
    static __wrap(ptr) {
        const obj = Object.create(Place.prototype);
        obj.__wbg_ptr = ptr;
        PlaceFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    static __unwrap(jsValue) {
        if (!(jsValue instanceof Place)) {
            return 0;
        }
        return jsValue.__destroy_into_raw();
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PlaceFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_place_free(ptr, 0);
    }
    /**
     * Its name in the table.
     * @returns {string}
     */
    get label() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_place_label(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Where it begins.
     * @returns {number}
     */
    get offset() {
        const ret = wasm.__wbg_get_place_offset(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * `settings`, `choice`, `slot`, `menu`, `record`, `files`, `crash` or `other`.
     * @returns {string}
     */
    get purpose() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_place_purpose(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * How long it is.
     * @returns {number}
     */
    get size() {
        const ret = wasm.__wbg_get_place_size(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Its name in the table.
     * @param {string} arg0
     */
    set label(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_place_label(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Where it begins.
     * @param {number} arg0
     */
    set offset(arg0) {
        wasm.__wbg_set_place_offset(this.__wbg_ptr, arg0);
    }
    /**
     * `settings`, `choice`, `slot`, `menu`, `record`, `files`, `crash` or `other`.
     * @param {string} arg0
     */
    set purpose(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_place_purpose(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * How long it is.
     * @param {number} arg0
     */
    set size(arg0) {
        wasm.__wbg_set_place_size(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) Place.prototype[Symbol.dispose] = Place.prototype.free;

/**
 * A plan for the reader that was checked. Whether that very reader is connected is asked after the yes, before the first write.
 */
export class Plan {
    static __wrap(ptr) {
        const obj = Object.create(Plan.prototype);
        obj.__wbg_ptr = ptr;
        PlanFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PlanFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_plan_free(ptr, 0);
    }
    /**
     * Whether this build can write it. No other does before it was tried on a reader.
     * @returns {boolean}
     */
    get can_begin() {
        const ret = wasm.plan_can_begin(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * What a restore brings. `None` for a set-up.
     * @returns {Restored | undefined}
     */
    get restored() {
        const ret = wasm.plan_restored(this.__wbg_ptr);
        return ret === 0 ? undefined : Restored.__wrap(ret);
    }
    /**
     * What a set-up changes. `None` for a restore.
     * @returns {Sets | undefined}
     */
    get sets() {
        const ret = wasm.plan_sets(this.__wbg_ptr);
        return ret === 0 ? undefined : Sets.__wrap(ret);
    }
}
if (Symbol.dispose) Plan.prototype[Symbol.dispose] = Plan.prototype.free;

/**
 * What to ask the chip. None of it can write its flash.
 */
export class Question {
    static __wrap(ptr) {
        const obj = Object.create(Question.prototype);
        obj.__wbg_ptr = ptr;
        QuestionFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        QuestionFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_question_free(ptr, 0);
    }
    /**
     * `security`: the ROM's 20 bytes of security information. `flash-id`: the three bytes that the flash chip answers.
     * `word`: four bytes at this address. `flash`: a range of the flash.
     * @returns {string}
     */
    get kind() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_question_kind(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * How many bytes the answer has.
     * @returns {number}
     */
    get length() {
        const ret = wasm.__wbg_get_question_length(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * The address, or where the range begins. 0 for the other two.
     * @returns {number}
     */
    get offset() {
        const ret = wasm.__wbg_get_question_offset(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * The slot, 0 or 1, whose firmware is asked for as a whole. That takes a while.
     * @returns {number | undefined}
     */
    get slot() {
        const ret = wasm.__wbg_get_question_slot(this.__wbg_ptr);
        return ret === 0xFFFFFF ? undefined : ret;
    }
    /**
     * `security`: the ROM's 20 bytes of security information. `flash-id`: the three bytes that the flash chip answers.
     * `word`: four bytes at this address. `flash`: a range of the flash.
     * @param {string} arg0
     */
    set kind(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_question_kind(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * How many bytes the answer has.
     * @param {number} arg0
     */
    set length(arg0) {
        wasm.__wbg_set_question_length(this.__wbg_ptr, arg0);
    }
    /**
     * The address, or where the range begins. 0 for the other two.
     * @param {number} arg0
     */
    set offset(arg0) {
        wasm.__wbg_set_question_offset(this.__wbg_ptr, arg0);
    }
    /**
     * The slot, 0 or 1, whose firmware is asked for as a whole. That takes a while.
     * @param {number | null} [arg0]
     */
    set slot(arg0) {
        wasm.__wbg_set_question_slot(this.__wbg_ptr, isLikeNone(arg0) ? 0xFFFFFF : arg0);
    }
}
if (Symbol.dispose) Question.prototype[Symbol.dispose] = Question.prototype.free;

/**
 * What is in a backup that may go back to a reader like the one that was checked.
 */
export class Restored {
    static __wrap(ptr) {
        const obj = Object.create(Restored.prototype);
        obj.__wbg_ptr = ptr;
        RestoredFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        RestoredFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_restored_free(ptr, 0);
    }
    /**
     * The day on which the backup was made.
     * @returns {string}
     */
    get date() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_restored_date(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * What stands against a whole start from it, in the words of the rules. It stops nothing: the reader was like that.
     * @returns {string[]}
     */
    get doubts() {
        const ret = wasm.__wbg_get_restored_doubts(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * `absent` or `whole`: whether inkswitch will be on it. `None` if that cannot be told.
     * @returns {string | undefined}
     */
    get inkswitch() {
        const ret = wasm.__wbg_get_restored_inkswitch(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * The model that its description names, if that is not the picked one. The address decides whose backup it is.
     * @returns {string | undefined}
     */
    get other_model() {
        const ret = wasm.__wbg_get_restored_other_model(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * What will be on the reader. `None` if its table is not one of the picked model's.
     * @returns {Overview | undefined}
     */
    get overview() {
        const ret = wasm.__wbg_get_restored_overview(this.__wbg_ptr);
        return ret === 0 ? undefined : Overview.__wrap(ret);
    }
    /**
     * The day on which the backup was made.
     * @param {string} arg0
     */
    set date(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_restored_date(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What stands against a whole start from it, in the words of the rules. It stops nothing: the reader was like that.
     * @param {string[]} arg0
     */
    set doubts(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_restored_doubts(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * `absent` or `whole`: whether inkswitch will be on it. `None` if that cannot be told.
     * @param {string | null} [arg0]
     */
    set inkswitch(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_restored_inkswitch(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The model that its description names, if that is not the picked one. The address decides whose backup it is.
     * @param {string | null} [arg0]
     */
    set other_model(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_restored_other_model(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What will be on the reader. `None` if its table is not one of the picked model's.
     * @param {Overview | null} [arg0]
     */
    set overview(arg0) {
        let ptr0 = 0;
        if (!isLikeNone(arg0)) {
            _assertClass(arg0, Overview);
            ptr0 = arg0.__destroy_into_raw();
        }
        wasm.__wbg_set_restored_overview(this.__wbg_ptr, ptr0);
    }
}
if (Symbol.dispose) Restored.prototype[Symbol.dispose] = Restored.prototype.free;

/**
 * The reader as it will be, and what is known of that.
 */
export class Sets {
    static __wrap(ptr) {
        const obj = Object.create(Sets.prototype);
        obj.__wbg_ptr = ptr;
        SetsFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        SetsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_sets_free(ptr, 0);
    }
    /**
     * The firmware of each slot. One without a name is no firmware: the slot is empty.
     * @returns {After[]}
     */
    get after() {
        const ret = wasm.__wbg_get_sets_after(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Whether both slots are marked as read-only afterwards.
     * @returns {boolean}
     */
    get apart() {
        const ret = wasm.__wbg_get_sets_apart(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether inkswitch comes with it: its loader, its table and its menu app.
     * @returns {boolean}
     */
    get comes() {
        const ret = wasm.__wbg_get_sets_comes(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * What starts if it is cut off, in the order of the writes.
     * @returns {Cut[]}
     */
    get cuts() {
        const ret = wasm.__wbg_get_sets_cuts(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * The slots, 0 or 1, with something that is not whole. It may be written over.
     * @returns {Uint8Array}
     */
    get damaged() {
        const ret = wasm.__wbg_get_sets_damaged(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * What goes, and is then only in the backup. Empty for one that does not say its name.
     * @returns {string[]}
     */
    get goes() {
        const ret = wasm.__wbg_get_sets_goes(this.__wbg_ptr);
        var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * The slots and all other parts, as they will be.
     * @returns {Overview}
     */
    get overview() {
        const ret = wasm.__wbg_get_sets_overview(this.__wbg_ptr);
        return Overview.__wrap(ret);
    }
    /**
     * Of two that stay: `one` if they are one firmware in two versions, `unsaid` if that cannot be told.
     * @returns {string | undefined}
     */
    get pair() {
        const ret = wasm.__wbg_get_sets_pair(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * What is known of the settings that the two share. `None` if nobody looked.
     * @returns {Sharing | undefined}
     */
    get shared() {
        const ret = wasm.__wbg_get_sets_shared(this.__wbg_ptr);
        return ret === 0 ? undefined : Sharing.__wrap(ret);
    }
    /**
     * The slot, 0 or 1, that the menu begins on.
     * @returns {number}
     */
    get start() {
        const ret = wasm.__wbg_get_sets_start(this.__wbg_ptr);
        return ret;
    }
    /**
     * Whether the partition table is written.
     * @returns {boolean}
     */
    get table() {
        const ret = wasm.__wbg_get_sets_table(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * The firmware of each slot. One without a name is no firmware: the slot is empty.
     * @param {After[]} arg0
     */
    set after(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sets_after(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether both slots are marked as read-only afterwards.
     * @param {boolean} arg0
     */
    set apart(arg0) {
        wasm.__wbg_set_sets_apart(this.__wbg_ptr, arg0);
    }
    /**
     * Whether inkswitch comes with it: its loader, its table and its menu app.
     * @param {boolean} arg0
     */
    set comes(arg0) {
        wasm.__wbg_set_sets_comes(this.__wbg_ptr, arg0);
    }
    /**
     * What starts if it is cut off, in the order of the writes.
     * @param {Cut[]} arg0
     */
    set cuts(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sets_cuts(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The slots, 0 or 1, with something that is not whole. It may be written over.
     * @param {Uint8Array | number[]} arg0
     */
    set damaged(arg0) {
        const ptr0 = passArray8ToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sets_damaged(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What goes, and is then only in the backup. Empty for one that does not say its name.
     * @param {string[]} arg0
     */
    set goes(arg0) {
        const ptr0 = passArrayJsValueToWasm0(arg0, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sets_goes(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The slots and all other parts, as they will be.
     * @param {Overview} arg0
     */
    set overview(arg0) {
        _assertClass(arg0, Overview);
        var ptr0 = arg0.__destroy_into_raw();
        wasm.__wbg_set_sets_overview(this.__wbg_ptr, ptr0);
    }
    /**
     * Of two that stay: `one` if they are one firmware in two versions, `unsaid` if that cannot be told.
     * @param {string | null} [arg0]
     */
    set pair(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sets_pair(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * What is known of the settings that the two share. `None` if nobody looked.
     * @param {Sharing | null} [arg0]
     */
    set shared(arg0) {
        let ptr0 = 0;
        if (!isLikeNone(arg0)) {
            _assertClass(arg0, Sharing);
            ptr0 = arg0.__destroy_into_raw();
        }
        wasm.__wbg_set_sets_shared(this.__wbg_ptr, ptr0);
    }
    /**
     * The slot, 0 or 1, that the menu begins on.
     * @param {number} arg0
     */
    set start(arg0) {
        wasm.__wbg_set_sets_start(this.__wbg_ptr, arg0);
    }
    /**
     * Whether the partition table is written.
     * @param {boolean} arg0
     */
    set table(arg0) {
        wasm.__wbg_set_sets_table(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) Sets.prototype[Symbol.dispose] = Sets.prototype.free;

/**
 * What two firmwares do to each other's settings.
 */
export class Sharing {
    static __wrap(ptr) {
        const obj = Object.create(Sharing.prototype);
        obj.__wbg_ptr = ptr;
        SharingFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        SharingFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_sharing_free(ptr, 0);
    }
    /**
     * The same for the card.
     * @returns {string}
     */
    get card_from() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_sharing_card_from(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * On the card.
     * @returns {string}
     */
    get card() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_sharing_card(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * How that was found: on a `reader`, in the `emulator`, or in the `source`.
     * @returns {string}
     */
    get flash_from() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_sharing_flash_from(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * In the reader's flash.
     * @returns {string}
     */
    get flash() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_sharing_flash(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The same for the card.
     * @param {string} arg0
     */
    set card_from(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sharing_card_from(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * On the card.
     * @param {string} arg0
     */
    set card(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sharing_card(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * How that was found: on a `reader`, in the `emulator`, or in the `source`.
     * @param {string} arg0
     */
    set flash_from(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sharing_flash_from(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * In the reader's flash.
     * @param {string} arg0
     */
    set flash(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_sharing_flash(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Sharing.prototype[Symbol.dispose] = Sharing.prototype.free;

/**
 * What a file is by its checksum.
 */
export class Whose {
    static __wrap(ptr) {
        const obj = Object.create(Whose.prototype);
        obj.__wbg_ptr = ptr;
        WhoseFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        WhoseFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_whose_free(ptr, 0);
    }
    /**
     * The name of the firmware.
     * @returns {string}
     */
    get firmware() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.__wbg_get_whose_firmware(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The version that the project's list gives it.
     * @returns {string | undefined}
     */
    get version() {
        const ret = wasm.__wbg_get_whose_version(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * The name of the firmware.
     * @param {string} arg0
     */
    set firmware(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_whose_firmware(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * The version that the project's list gives it.
     * @param {string | null} [arg0]
     */
    set version(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_whose_version(this.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) Whose.prototype[Symbol.dispose] = Whose.prototype.free;

/**
 * The readers in the order to show them: what works first, and then A to Z.
 *
 * # Errors
 * If the data does not fit. A test holds that it does.
 * @returns {Model[]}
 */
export function models() {
    const ret = wasm.models();
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}

/**
 * The known firmwares, in the order of the data.
 *
 * # Errors
 * If the data does not fit. A test holds that it does.
 * @returns {Firmware[]}
 */
export function releases() {
    const ret = wasm.releases();
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]);
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_string_get_79aced79d7fa0b56: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_a69a1cfc42edeaa0: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_after_new: function(arg0) {
            const ret = After.__wrap(arg0);
            return ret;
        },
        __wbg_after_unwrap: function(arg0) {
            const ret = After.__unwrap(arg0);
            return ret;
        },
        __wbg_cut_new: function(arg0) {
            const ret = Cut.__wrap(arg0);
            return ret;
        },
        __wbg_cut_unwrap: function(arg0) {
            const ret = Cut.__unwrap(arg0);
            return ret;
        },
        __wbg_doubt_new: function(arg0) {
            const ret = Doubt.__wrap(arg0);
            return ret;
        },
        __wbg_doubt_unwrap: function(arg0) {
            const ret = Doubt.__unwrap(arg0);
            return ret;
        },
        __wbg_firmware_new: function(arg0) {
            const ret = Firmware.__wrap(arg0);
            return ret;
        },
        __wbg_holding_new: function(arg0) {
            const ret = Holding.__wrap(arg0);
            return ret;
        },
        __wbg_holding_unwrap: function(arg0) {
            const ret = Holding.__unwrap(arg0);
            return ret;
        },
        __wbg_model_new: function(arg0) {
            const ret = Model.__wrap(arg0);
            return ret;
        },
        __wbg_offer_new: function(arg0) {
            const ret = Offer.__wrap(arg0);
            return ret;
        },
        __wbg_place_new: function(arg0) {
            const ret = Place.__wrap(arg0);
            return ret;
        },
        __wbg_place_unwrap: function(arg0) {
            const ret = Place.__unwrap(arg0);
            return ret;
        },
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./rules_bg.js": import0,
    };
}

const AfterFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_after_free(ptr, 1));
const BackupFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_backup_free(ptr, 1));
const CheckFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_check_free(ptr, 1));
const ChoicesFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_choices_free(ptr, 1));
const CutFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_cut_free(ptr, 1));
const DoubtFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_doubt_free(ptr, 1));
const FileFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_file_free(ptr, 1));
const FirmwareFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_firmware_free(ptr, 1));
const FoundFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_found_free(ptr, 1));
const HoldingFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_holding_free(ptr, 1));
const ListsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_lists_free(ptr, 1));
const ModelFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_model_free(ptr, 1));
const OfferFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_offer_free(ptr, 1));
const OverviewFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_overview_free(ptr, 1));
const PlaceFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_place_free(ptr, 1));
const PlanFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_plan_free(ptr, 1));
const QuestionFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_question_free(ptr, 1));
const RestoredFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_restored_free(ptr, 1));
const SetsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_sets_free(ptr, 1));
const SharingFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_sharing_free(ptr, 1));
const WhoseFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_whose_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new Error(`expected instance of ${klass.name}`);
    }
}

function getArrayJsValueFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    wasm.__externref_drop_slice(ptr, len);
    return result;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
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
    if (len <= 12) {
        const mem = getUint8ArrayMemory0();
        const end = ptr + len;
        let str = '';
        let i = ptr;
        for (; i + 4 <= end; i += 4) {
            const a = mem[i], b = mem[i + 1], c = mem[i + 2], d = mem[i + 3];
            if ((a | b | c | d) > 0x7F) break;
            str += String.fromCharCode(a, b, c, d);
        }
        for (; i < end; i++) {
            if (mem[i] > 0x7F) break;
            str += String.fromCharCode(mem[i]);
        }
        if (i === end) return str;
    }
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passArrayJsValueToWasm0(array, malloc) {
    const ptr = malloc(array.length * 4, 4) >>> 0;
    for (let i = 0; i < array.length; i++) {
        const add = addToExternrefTable0(array[i]);
        getDataViewMemory0().setUint32(ptr + 4 * i, add, true);
    }
    WASM_VECTOR_LEN = array.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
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

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('rules_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };

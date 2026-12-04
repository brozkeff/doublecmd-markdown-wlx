// Copyright (C) 2026 Martin Brozkeff Malec
// Licensed under the EUPL, Version 1.2.

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <richedit.h>

#include <string.h>

static BOOL CALLBACK load_rich_edit(PINIT_ONCE once, PVOID parameter, PVOID *context) {
    (void)once;
    (void)parameter;
    (void)context;
    HMODULE library = LoadLibraryExW(L"msftedit.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (library == NULL) {
        return FALSE;
    }

    // The Rich Edit window class is process-wide. Keep its system DLL loaded
    // across WLX unloads, including when the host uses the same class.
    HMODULE pinned = NULL;
    const BOOL success = GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
        (LPCWSTR)library, &pinned);
    FreeLibrary(library);
    return success;
}

struct DocumentStream {
    const char *next;
    size_t remaining;
};

static DWORD CALLBACK read_document(DWORD_PTR cookie, LPBYTE buffer, LONG capacity,
                                    LONG *written) {
    struct DocumentStream *source = (struct DocumentStream *)cookie;
    const size_t available = (size_t)capacity;
    const size_t count = source->remaining < available ? source->remaining : available;
    memcpy(buffer, source->next, count);
    source->next += count;
    source->remaining -= count;
    *written = (LONG)count;
    return 0;
}

void *markdown_wlx_create(void *parent_handle, const char *rtf, size_t length) {
    static INIT_ONCE rich_edit_loaded = INIT_ONCE_STATIC_INIT;
    const HWND parent = (HWND)parent_handle;
    RECT bounds = {0};
    if (rtf == NULL || length == 0 || !GetClientRect(parent, &bounds) ||
        !InitOnceExecuteOnce(&rich_edit_loaded, load_rich_edit, NULL, NULL)) {
        return NULL;
    }

    // Double Commander sizes and focuses the returned child HWND.
    const HWND view = CreateWindowExW(
        0, MSFTEDIT_CLASS, L"",
        WS_CHILD | WS_VSCROLL | WS_TABSTOP | ES_MULTILINE | ES_READONLY,
        0, 0, bounds.right, bounds.bottom, parent, NULL, NULL, NULL);
    if (view == NULL) {
        return NULL;
    }

    SendMessageW(view, EM_AUTOURLDETECT, 0, 0);
    // The entire rendered RTF is bounded by the Rust caller to a signed int.
    SendMessageW(view, EM_EXLIMITTEXT, 0, (LPARAM)length);
    struct DocumentStream source = {rtf, length};
    EDITSTREAM stream = {(DWORD_PTR)&source, 0, read_document};
    SendMessageW(view, EM_STREAMIN, SF_RTF, (LPARAM)&stream);
    if (stream.dwError != 0) {
        DestroyWindow(view);
        return NULL;
    }
    SendMessageW(view, EM_SETSEL, 0, 0);
    ShowWindow(view, SW_SHOWNA);
    return view;
}

void markdown_wlx_destroy(void *window_handle) {
    DestroyWindow((HWND)window_handle);
}

// Copied from gpuicn 0.17.0 (MIT, https://github.com/karyalabs/gpuicn).
//
// MIT License
//
// Copyright (c) 2026 gpuicn contributors
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use gpui::{App, ElementId, FocusHandle, Window};

/// Focuses a modal when it opens and returns focus when it closes.
struct FocusState {
    open: bool,
    popup: FocusHandle,
    return_to: Option<FocusHandle>,
}
pub(crate) fn prepare_modal(
    id: ElementId,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let state = window.use_keyed_state((id, "modal-focus"), cx, |_, cx| FocusState {
        open: false,
        popup: cx.focus_handle(),
        return_to: None,
    });
    state.update(cx, |state, cx| {
        if open && !state.open {
            state.return_to = window.focused(cx);
            state.popup.focus(window, cx);
        } else if !open && state.open {
            if (state.popup.contains_focused(window, cx) || window.focused(cx).is_none())
                && let Some(previous) = state.return_to.take()
            {
                previous.focus(window, cx);
            }
            state.return_to = None;
        }
        state.open = open;
        state.popup.clone()
    })
}

// SPDX-License-Identifier: GPL-3.0-or-later
// Starts the Qt application and the QML window.
#pragma once
#include <cstdint>

// check: open every page once, then quit; non-zero if QML reported problems.
int32_t preflight_run(bool check);

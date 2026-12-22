import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const host = readFileSync(fileURLToPath(new URL("../src/ardia/win/host.cc", import.meta.url)), "utf8");

const definition = (signature) => {
  const start = host.indexOf(signature);
  assert.notEqual(start, -1, `host.cc defines ${signature}`);
  return host.slice(start, host.indexOf("\n}\n", start) + 3);
};

const MODEL = `
#include <cstdio>
#include <cstdlib>

using HWND = int;
using UINT = unsigned;
using WPARAM = unsigned long long;
using LPARAM = long long;
using LRESULT = long long;
using UINT_PTR = unsigned long long;
using DWORD_PTR = unsigned long long;
#define CALLBACK
#define LOWORD(value) ((value) & 0xFFFF)
constexpr UINT WM_DESTROY = 0x2, WM_ACTIVATE = 0x6, WM_WINDOWPOSCHANGED = 0x47, WM_NCDESTROY = 0x82,
               WM_SYSCOMMAND = 0x112;
constexpr WPARAM SC_SIZE = 0xF000, SC_MOVE = 0xF010, WA_INACTIVE = 0;

bool tasks_run = false;
bool ran_in_loop = false;
int passed_on = 0;

namespace base {
struct CurrentThread {
  struct ScopedAllowApplicationTasksInNativeNestedLoop {
    bool before = tasks_run;
    ScopedAllowApplicationTasksInNativeNestedLoop() { tasks_run = true; }
    ~ScopedAllowApplicationTasksInNativeNestedLoop() { tasks_run = before; }
  };
};
}

struct Host {
  static Host* Get() { static Host host; return &host; }
  void ParentDestroying(HWND) {}
  void ParentMoved(HWND) {}
  void ParentActivated(HWND) {}
};
template <class Procedure> void RemoveWindowSubclass(HWND, Procedure, UINT_PTR) {}
LRESULT DefSubclassProc(HWND, UINT message, WPARAM, LPARAM) {
  ++passed_on;
  ran_in_loop = tasks_run;
  return message;
}
`;

const SCENARIOS = `
void Check(bool ok, UINT message, WPARAM command) {
  if (!ok) {
    std::fprintf(stderr, "message %x command %llx\\n", message, command);
    std::exit(1);
  }
}

int main() {
  for (UINT message = 0; message < 0x400; ++message) {
    for (WPARAM command = 0xF000; command < 0xF200; ++command) {
      for (int start = 0; start < 2; ++start) {
        const bool before = start == 1;
        tasks_run = before;
        passed_on = 0;
        const LRESULT answer = ParentProcedure(1, message, command, 0, 0, 0);
        const bool loops = message == WM_SYSCOMMAND && command < 0xF020;
        Check(ran_in_loop == (loops || before), message, command);
        Check(tasks_run == before && passed_on == 1 && answer == message, message, command);
      }
    }
  }
}
`;

test("the engine keeps working while Windows moves or sizes the app's window", { skip: process.platform === "win32" && !process.env.CXX }, () => {
  const scratch = mkdtempSync(join(tmpdir(), "ardia-size-move-"));
  try {
    const source = join(scratch, "size_move.cc");
    const binary = join(scratch, "size_move.exe");
    writeFileSync(
      source,
      [MODEL, definition("bool MovesOrSizes(WPARAM command) {"), definition("LRESULT CALLBACK ParentProcedure("), SCENARIOS].join("\n"),
    );
    execFileSync(process.env.CXX ?? "c++", ["-std=c++20", "-O1", source, "-o", binary]);
    execFileSync(binary, { stdio: ["ignore", "ignore", "inherit"] });
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});

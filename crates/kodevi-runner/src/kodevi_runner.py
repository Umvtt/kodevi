"""Kodevi runs a student's program through this file.

Usage: python -I -X utf8 -u -B kodevi_runner.py <nonce> <program.py> [adim]

The program's own output goes to stdout and stderr as usual. Messages for
Kodevi go to stderr as single lines that start with the ASCII record
separator and the nonce, a random value Kodevi makes for every run, so text
the program prints can never be taken for a message.

With "adim" (Adım adım çalıştır), the program stops before each line of the
student's file: a "step" message says which line and the variables, then
the wrapper waits for Kodevi on stdin: the record separator, the nonce and
"adim" (go to the next line) or "devam" (run on without stopping).
"""

import builtins
import json
import linecache
import os
import sys
import tokenize
import traceback
import types

RUNNER = os.path.normcase(os.path.abspath(__file__))

# What a variable snapshot may cost: a short text per value, a few items
# per collection, a few variables per frame.
VALUE_LIMIT = 200
ITEM_LIMIT = 10
VARIABLE_LIMIT = 40
FRAME_LIMIT = 40

# Only these types are shown by value. Anything else (the student's own
# classes, subclasses of these) is shown by its type name, because asking
# it for its text could run the student's code again.
SCALARS = (int, float, bool, complex, type(None))
TEXTS = (str, bytes)
SEQUENCES = (list, tuple, set, frozenset)
# Not shown as variables: they are the program's parts, not its values.
SKIPPED = (
    types.ModuleType,
    types.FunctionType,
    types.BuiltinFunctionType,
    types.MethodType,
    type,
)


def short(text, limit=VALUE_LIMIT):
    if len(text) > limit:
        return text[: limit - 1] + "\u2026"
    return text


def safe_repr(value, depth=0):
    kind = type(value)
    # A very long whole number: its digits would be cut at VALUE_LIMIT
    # anyway, and past 4300 digits repr() raises ValueError, which used to
    # break the error report and Adım adım (D-133).
    if kind is int and value.bit_length() > 660:
        return "yaklaşık %d basamaklı bir sayı" % (int(value.bit_length() * 0.30103) + 1)
    if kind in SCALARS:
        return repr(value)
    if kind in TEXTS:
        return repr(value[:VALUE_LIMIT])
    if kind is range:
        return repr(value)
    if depth >= 2:
        if kind in SEQUENCES or kind is dict:
            return "\u2026"
        return "<" + kind.__name__ + ">"
    if kind in SEQUENCES:
        items = []
        for index, item in enumerate(value):
            if index == ITEM_LIMIT:
                items.append("\u2026")
                break
            items.append(safe_repr(item, depth + 1))
        inner = ", ".join(items)
        if kind is list:
            return "[" + inner + "]"
        if kind is tuple:
            return "(" + inner + ("," if len(items) == 1 else "") + ")"
        if not items:
            return kind.__name__ + "()"
        return "{" + inner + "}"
    if kind is dict:
        items = []
        for index, (key, item) in enumerate(value.items()):
            if index == ITEM_LIMIT:
                items.append("\u2026")
                break
            items.append(safe_repr(key, depth + 1) + ": " + safe_repr(item, depth + 1))
        return "{" + ", ".join(items) + "}"
    return "<" + kind.__name__ + " nesnesi>"


def snapshot(names):
    found = []
    for name, value in names.items():
        if name.startswith("__") or isinstance(value, SKIPPED):
            continue
        if len(found) == VARIABLE_LIMIT:
            break
        kind = type(value)
        entry = {"name": name, "type": kind.__name__, "value": short(safe_repr(value))}
        if kind in SEQUENCES or kind in TEXTS or kind is dict or kind is range:
            entry["length"] = len(value)
        found.append(entry)
    return found


def char_column(filename, lineno, byte_column):
    """Python counts columns in UTF-8 bytes; Kodevi counts characters."""
    if byte_column is None or not lineno:
        return 0
    line = linecache.getline(filename, lineno)
    return len(line.encode("utf-8")[:byte_column].decode("utf-8", "replace")) + 1


# Alıştırma kontrolü and Hızlı dene only need input() and print(). There
# the program may not write, delete or rename files, start programs, load
# native code or use the network. This is a second fence behind reading
# the code first: Python's audit hooks are not a sandbox, but they stop
# the usual ways, also hidden ones like __import__("o" + "s").
GUARDED = frozenset(
    """
    os.remove os.rmdir os.rename os.mkdir os.chmod os.chown os.link
    os.symlink os.truncate os.utime os.chflags os.lchflags os.lchown
    os.lchmod os.mkfifo os.mknod os.removexattr os.setxattr
    shutil.rmtree shutil.copyfile shutil.copytree shutil.copymode
    shutil.copystat shutil.copyxattr shutil.move shutil.chown
    shutil.make_archive shutil.unpack_archive
    subprocess.Popen os.system os.exec os.posix_spawn os.spawn
    os.startfile os.fork os.forkpty os.kill os.killpg os.add_dll_directory
    pty.spawn
    ctypes.dlopen ctypes.dlsym ctypes.cdata ctypes.call_function
    ctypes.addressof ctypes.string_at ctypes.wstring_at ctypes.set_errno
    socket.connect socket.bind socket.sendto socket.sendmsg
    socket.getaddrinfo socket.gethostbyname socket.gethostbyaddr
    webbrowser.open winreg.CreateKey winreg.DeleteKey winreg.DeleteValue
    winreg.SetValue winreg.ConnectRegistry _winapi.CreateProcess
    _winapi.CreateFile _winapi.CreateNamedPipe
    """.split()
)
GUARDED_MODULES = frozenset(("ctypes", "_ctypes", "_winapi", "winreg", "_posixsubprocess"))
GUARD_MESSAGE = (
    "Alıştırma kontrolünde ve Hızlı dene'de program dosya yazamaz, "
    "silemez, başka program çalıştıramaz ve internete bağlanamaz"
)


def install_guard():
    writing = (
        getattr(os, "O_WRONLY", 0)
        | getattr(os, "O_RDWR", 0)
        | getattr(os, "O_APPEND", 0)
        | getattr(os, "O_CREAT", 0)
        | getattr(os, "O_TRUNC", 0)
    )
    refused = PermissionError

    def guard(event, args):
        if event == "open":
            mode = args[1] if len(args) > 1 else None
            flags = args[2] if len(args) > 2 else 0
            wants_write = isinstance(mode, str) and any(c in mode for c in "wax+")
            if wants_write or (isinstance(flags, int) and flags & writing):
                raise refused(GUARD_MESSAGE)
        elif event == "import":
            if args and str(args[0]).split(".")[0] in GUARDED_MODULES:
                raise refused(GUARD_MESSAGE)
        elif event in GUARDED:
            raise refused(GUARD_MESSAGE)

    sys.addaudithook(guard)


def main():
    nonce = sys.argv[1]
    path = os.path.abspath(sys.argv[2])
    stepping = {"on": len(sys.argv) > 3 and sys.argv[3] == "adim"}
    # Alıştırma kontrolü: no prompts, so only the answers are compared.
    checking = len(sys.argv) > 3 and sys.argv[3] == "kontrol"
    control = "\x1e" + nonce

    def send(kind, **data):
        data["t"] = kind
        for stream in (sys.stdout, sys.stderr):
            try:
                stream.flush()
            except Exception:
                pass
        line = "\x1e" + nonce + json.dumps(data, ensure_ascii=True) + "\n"
        os.write(2, line.encode("ascii"))

    def kodevi_input(prompt=""):
        if prompt != "" and not checking:
            sys.stdout.write(str(prompt))
        sys.stdout.flush()
        # Which line of the student's file asked, so Kodevi can light it.
        frame = sys._getframe(1)
        while frame is not None and frame.f_code.co_filename != path:
            frame = frame.f_back
        if frame is None:
            send("input")
        else:
            send("input", line=frame.f_lineno)
        line = sys.stdin.readline()
        if not line:
            raise EOFError("EOF when reading a line")
        if line.endswith("\n"):
            line = line[:-1]
        if line.endswith("\r"):
            line = line[:-1]
        return line

    def message_of(exc):
        try:
            return str(exc)
        except Exception:
            return ""

    def report(exc):
        # The traceback's summaries and its live frames, side by side, so
        # each summary gets its frame's variables.
        summaries = traceback.extract_tb(exc.__traceback__)
        live = [frame for frame, _ in traceback.walk_tb(exc.__traceback__)]
        pairs = [
            (summary, frame)
            for summary, frame in zip(summaries, live)
            if os.path.normcase(os.path.abspath(summary.filename)) != RUNNER
        ]
        kept = [summary for summary, _ in pairs]
        # Deep recursion leaves a thousand frames: send the first few and
        # the last ones.
        skipped = max(0, len(pairs) - FRAME_LIMIT)
        if skipped:
            pairs = pairs[: FRAME_LIMIT // 4] + pairs[len(pairs) - (FRAME_LIMIT - FRAME_LIMIT // 4) :]
        frames = []
        for summary, frame in pairs:
            entry = {
                "file": summary.filename,
                "line": summary.lineno or 0,
                "function": summary.name,
                "code": summary.line or "",
                "variables": snapshot(frame.f_locals),
            }
            colno = getattr(summary, "colno", None)
            end_colno = getattr(summary, "end_colno", None)
            end_lineno = getattr(summary, "end_lineno", None)
            if colno is not None and end_colno is not None:
                entry["column"] = char_column(summary.filename, summary.lineno, colno)
                entry["end_line"] = end_lineno or summary.lineno or 0
                entry["end_column"] = char_column(
                    summary.filename, entry["end_line"], end_colno
                )
            frames.append(entry)
        text = []
        if frames:
            text.append("Traceback (most recent call last):\n")
            # Formatting the summary folds repeated lines, as Python does.
            text.extend(traceback.StackSummary.from_list(kept).format())
        text.extend(traceback.format_exception_only(type(exc), exc))
        data = {
            "type": type(exc).__name__,
            # The class and its parents, for the error helper's rules; and
            # whether Python itself defines it or the program does.
            "classes": [c.__name__ for c in type(exc).__mro__ if c is not object],
            "builtin": type(exc).__module__ == "builtins",
            "message": message_of(exc),
            "frames": frames,
            "skipped_frames": skipped,
            "text": "".join(text),
        }
        # Earlier errors this one came from ("During handling of the above
        # exception..."), innermost cause first, at most a few.
        chain = []
        seen = {id(exc)}
        earlier = exc.__cause__ or (None if exc.__suppress_context__ else exc.__context__)
        while earlier is not None and id(earlier) not in seen and len(chain) < 5:
            seen.add(id(earlier))
            chain.append({"type": type(earlier).__name__, "message": message_of(earlier)})
            earlier = earlier.__cause__ or (
                None if earlier.__suppress_context__ else earlier.__context__
            )
        if chain:
            data["chain"] = chain
        if isinstance(exc, SyntaxError):
            data["message"] = exc.msg or ""
            data["file"] = exc.filename or ""
            # Python gives -1 for some positions (end_offset of "unexpected
            # indent"); Kodevi reads them as unsigned, so never send one.
            data["line"] = max(exc.lineno or 0, 0)
            data["column"] = max(exc.offset or 0, 0)
            end_line = getattr(exc, "end_lineno", None) or 0
            end_column = getattr(exc, "end_offset", None) or 0
            data["end_line"] = end_line if end_line > 0 else data["line"]
            data["end_column"] = end_column if end_column > 0 else data["column"]
        send("error", **data)

    def wait_for_kodevi():
        while True:
            line = sys.stdin.readline()
            if not line:
                # Kodevi closed the input: run on.
                stepping["on"] = False
                break
            line = line.rstrip("\r\n")
            if line == control + "adim":
                return
            if line == control + "devam":
                stepping["on"] = False
                break
        sys.settrace(None)

    def trace_lines(frame, event, arg):
        if not stepping["on"]:
            return None
        if event == "line":
            send(
                "step",
                line=frame.f_lineno,
                function=frame.f_code.co_name,
                variables=snapshot(frame.f_locals),
            )
            wait_for_kodevi()
            if not stepping["on"]:
                return None
        return trace_lines

    def trace_calls(frame, event, arg):
        # Only the student's file; not generator expressions or lambdas,
        # whose steps would repeat the line they are on.
        code = frame.f_code
        if not stepping["on"] or code.co_filename != path:
            return None
        if code.co_name.startswith("<") and code.co_name != "<module>":
            return None
        return trace_lines

    folder = os.path.dirname(path)
    os.chdir(folder)
    sys.path.insert(0, folder)
    sys.argv = [path]
    builtins.input = kodevi_input

    module = types.ModuleType("__main__")
    module.__file__ = path
    module.__builtins__ = builtins
    sys.modules["__main__"] = module
    try:
        with tokenize.open(path) as source:
            code = compile(source.read(), path, "exec", dont_inherit=True)
        if stepping["on"]:
            sys.settrace(trace_calls)
        if checking:
            install_guard()
        try:
            exec(code, module.__dict__)
        finally:
            sys.settrace(None)
    except SystemExit as exc:
        if exc.code is None:
            return 0
        if isinstance(exc.code, int):
            return exc.code
        print(exc.code, file=sys.stderr)
        return 1
    except BaseException as exc:
        report(exc)
        return 1
    return 0


if __name__ == "__main__":
    status = main()
    try:
        sys.stdout.flush()
        sys.stderr.flush()
    except Exception:
        pass
    sys.exit(status)

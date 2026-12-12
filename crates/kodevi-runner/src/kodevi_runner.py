"""Kodevi runs a student's program through this file.

Usage: python -I -X utf8 -u -B kodevi_runner.py <nonce> <program.py>

The program's own output goes to stdout and stderr as usual. Messages for
Kodevi go to stderr as single lines that start with the ASCII record
separator and the nonce, a random value Kodevi makes for every run, so text
the program prints can never be taken for a message.
"""

import builtins
import json
import os
import sys
import tokenize
import traceback
import types

RUNNER = os.path.normcase(os.path.abspath(__file__))


def main():
    nonce = sys.argv[1]
    path = os.path.abspath(sys.argv[2])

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
        if prompt != "":
            sys.stdout.write(str(prompt))
        sys.stdout.flush()
        send("input")
        line = sys.stdin.readline()
        if not line:
            raise EOFError("EOF when reading a line")
        if line.endswith("\n"):
            line = line[:-1]
        if line.endswith("\r"):
            line = line[:-1]
        return line

    def report(exc):
        frames = [
            f
            for f in traceback.extract_tb(exc.__traceback__)
            if os.path.normcase(os.path.abspath(f.filename)) != RUNNER
        ]
        text = []
        if frames:
            text.append("Traceback (most recent call last):\n")
            text.extend(traceback.format_list(frames))
        text.extend(traceback.format_exception_only(type(exc), exc))
        data = {
            "type": type(exc).__name__,
            "message": str(exc),
            "frames": [
                {
                    "file": f.filename,
                    "line": f.lineno or 0,
                    "function": f.name,
                    "code": f.line or "",
                }
                for f in frames
            ],
            "text": "".join(text),
        }
        if isinstance(exc, SyntaxError):
            data["message"] = exc.msg or ""
            data["file"] = exc.filename or ""
            data["line"] = exc.lineno or 0
            data["column"] = exc.offset or 0
        send("error", **data)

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
        exec(code, module.__dict__)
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

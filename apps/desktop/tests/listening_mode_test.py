"""Run the listening UI contract with the assembled module and a controlled player."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def main() -> int:
    runner = sys.argv[1]
    module = Path(sys.argv[2])
    test = Path(__file__).with_name("tst_listening_mode.qml")
    with tempfile.TemporaryDirectory(prefix="echo-listening-test-") as temp:
        imports = Path(temp)
        staged = imports / "EchoDesktop"
        staged.mkdir()
        shutil.copytree(module / "qml", staged / "qml")
        # The standalone runner reads the module off disk. The packaged
        # executable retains its resource preference and C++ transport.
        entries = (module / "qmldir").read_text().splitlines()
        (staged / "qmldir").write_text("\n".join(row for row in entries if not row.startswith("prefer ")) + "\n")
        return subprocess.call(
            [runner, "-import", str(imports), "-input", str(test)],
            env={**os.environ, "QT_QPA_PLATFORM": "offscreen", "QT_QUICK_CONTROLS_STYLE": "Basic"},
        )


if __name__ == "__main__":
    sys.exit(main())

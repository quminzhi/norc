"""Serialize local read/modify/write operations across study commands."""

from contextlib import contextmanager
import sys


@contextmanager
def project_lock(root, name):
    folder = root / "target"
    folder.mkdir(exist_ok=True)
    # Keep the file in place so waiters always lock the same file.
    # Closing the descriptor releases the lock, including on exceptions.
    with (folder / f"{name}.lock").open("a+b") as lock:
        if sys.platform == "win32":
            import msvcrt
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK, 1)
        else:
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX)
        yield

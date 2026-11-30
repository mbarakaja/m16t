"""Compute the ``href`` a reference should emit.

We deliberately emit a *source-relative* ``.md#anchor`` link and let Zensical's
own ``LinksTreeprocessor`` convert it to the final URL. That reuses Zensical's
URL logic, so directory URLs, the site base path, and ``build`` vs ``serve`` all
work without us reimplementing them.

Both paths are docs-relative POSIX paths (as Zensical hands them to ``render``).
"""

from __future__ import annotations

import posixpath


def reference_href(from_src: str, to_src: str, anchor: str) -> str:
    """Return the ``href`` for a reference on ``from_src`` pointing at ``to_src``.

    - Same page → a bare ``#anchor`` (Zensical leaves anchor-only links alone).
    - Cross page → a ``.md`` path relative to the referrer's directory, plus the
      fragment; ``LinksTreeprocessor`` rewrites the ``.md`` part.
    """
    if from_src == to_src:
        return f"#{anchor}"

    from_dir = posixpath.dirname(from_src)
    rel = posixpath.relpath(to_src, start=from_dir or ".")
    return f"{rel}#{anchor}"

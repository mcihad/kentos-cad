"""KentOS CAD from Python (docs/adr/0131).

``kentos.cad`` holds everything: a drawing opened without a window
(:class:`kentos.cad.Document`) and every product command of the catalog under
its own name with its types (``kentos.cad.polygon.create``,
``kentos.cad.entities.set`` …). ``kentos.standards`` runs the standard rule
packages, ``kentos.ext`` is what an extension's code imports.
"""

from . import cad
from ._native import __version__

__all__ = ["__version__", "cad"]

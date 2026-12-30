def place(canvas, x, y, z):
    _draw(canvas, x, y, z)
    return _distance(x, y, z)


def _draw(canvas, x, y, z):
    canvas.point(x, y, z)


def _distance(x, y, z):
    return x * x + y * y + z * z

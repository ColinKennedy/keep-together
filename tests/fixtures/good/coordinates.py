def place(canvas, point):
    _draw(canvas, point)
    return _distance(point)


def _draw(canvas, point):
    canvas.point(point.x, point.y, point.z)


def _distance(point):
    return point.x**2 + point.y**2 + point.z**2

def run(options):
    results = _collect(options)
    return _render(options, results)


def _collect(request):
    return _search(request)


def _search(query):
    return (query.paths, query.recursive)


def _render(settings, results):
    return (settings.format, results)

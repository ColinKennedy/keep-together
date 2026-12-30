def run(options):
    results = _collect(options.search)
    return _render(options.format, results)


def _collect(request):
    return _search(request)


def _search(query):
    return (query.paths, query.recursive)


def _render(output_format, results):
    return (output_format, results)

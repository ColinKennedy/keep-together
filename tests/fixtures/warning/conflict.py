def run(lookup):
    options, package, version = lookup()
    _show(options, package, version)
    _save(options, package, version)


def _show(options, package, version):
    print(options.format, package, version)


def _save(options, package, version):
    print(options.folder, package, version)

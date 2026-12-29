def run(lookup):
    options, package, version = lookup()
    _show(options.format, package, version)
    _save(options.folder, package, version)


def _show(output_format, package, version):
    print(output_format, package, version)


def _save(folder, package, version):
    print(folder, package, version)

def report(lookup):
    package = lookup()
    _display(package)
    return _key(package)


def _display(package):
    print(package.name, package.version, package.location)


def _key(package):
    return (package.name, package.version, package.location)

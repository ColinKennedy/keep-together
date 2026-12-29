def report(lookup):
    name, version, location = lookup()
    _display(name, version, location)
    return _key(name, version, location)


def _display(name, version, location):
    print(name, version, location)


def _key(name, version, location):
    return (name, version, location)

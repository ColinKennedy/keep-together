def validate(config):
    _check_paths(config.paths)
    _check_remote(config.remote)
    _check_cache(config.cache)


def _check_paths(paths):
    assert paths


def _check_remote(remote):
    assert remote


def _check_cache(cache):
    assert cache

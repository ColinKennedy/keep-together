def validate(config):
    _check_paths(config)
    _check_remote(config)
    _check_cache(config)


def inspect_settings(settings):
    _check_cache(settings)
    _check_paths(settings)
    _check_remote(settings)


def _check_paths(config):
    assert config.paths


def _check_remote(config):
    assert config.remote


def _check_cache(config):
    assert config.cache

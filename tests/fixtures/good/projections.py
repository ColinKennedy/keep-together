def test_count(fetch):
    result = fetch()
    assert len(_images(result)) == len(_records(result))


def test_empty(fetch):
    result = fetch()
    assert not _images(result)
    assert not _records(result)


def _images(result):
    return result.content


def _records(result):
    return result.metadata

def score(case):
    return _measurement(case), _outcome(case)


def _measurement(case):
    return case.scores or case.metrics


def _outcome(case):
    return case.expected or case.labels

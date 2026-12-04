import logging

logger = logging.getLogger(__name__)


def check(raw: str) -> None:
    try:
        int(raw)
    except Exception as e:
        logger.error("failed: %s", e)

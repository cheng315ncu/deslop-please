from app.queue import RunQueue

def test_items() -> None:
    queue = RunQueue(2)
    queue.items.append(1)
    assert queue.items[-1] == 1

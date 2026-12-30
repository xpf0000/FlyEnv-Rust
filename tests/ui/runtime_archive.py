"""Verify the native receipt against the published directory and executable."""
import json


def installed_receipt(receipt, binary, url):
    data = json.loads(receipt.read_text())
    folder = receipt.parent.stat()
    info = binary.stat()
    assert data["url"] == url, data["url"]
    assert data["directory"] == [folder.st_dev, folder.st_ino]
    assert data["executable"]["identity"][:2] == [info.st_dev, info.st_ino]
    assert data["executable"]["size"] == info.st_size > 0
    assert not receipt.is_symlink() and not binary.is_symlink()

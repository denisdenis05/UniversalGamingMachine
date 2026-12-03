#!/usr/bin/env python3
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import ssl
import subprocess
import tempfile
import urllib.parse

LOCALSEND_PORT = 53317
REQUEST_TIMEOUT_SECONDS = 30
FIXTURE_FILENAME = "gaming-console-transfer-check.iso"
PROTOCOL_VERSION = "2.2"


def main():
    parser = argparse.ArgumentParser(description="Send a synthetic ISO through a running LocalSend receiver")
    parser.add_argument("host")
    options = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="gaming-console-transfer-") as temporary:
        staging = Path(temporary)
        contents = staging / "contents"
        contents.mkdir()
        (contents / "SYSTEM.CNF").write_text("BOOT2 = cdrom0:\\SLUS_123.45;1\nVER = 1.00\nVMODE = NTSC\n")
        (contents / "SLUS_123.45").write_text("Synthetic transfer fixture, not a game")
        image = staging / FIXTURE_FILENAME
        subprocess.run(["genisoimage", "-quiet", "-o", str(image), str(contents)], check=True)
        certificate = staging / "certificate.pem"
        private_key = staging / "private-key.pem"
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", str(private_key), "-out", str(certificate), "-days", "1", "-subj", "/CN=GamingConsoleVerification"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
        context.check_hostname = False
        context.verify_mode = ssl.CERT_NONE
        context.load_cert_chain(certificate, private_key)
        connection = http.client.HTTPSConnection(options.host, LOCALSEND_PORT, context=context, timeout=REQUEST_TIMEOUT_SECONDS)
        def request(method, path, body=None, content_type="application/json"):
            connection.request(method, "/api/localsend/v2/" + path, body=body, headers={"Content-Type": content_type})
            response = connection.getresponse()
            payload = response.read()
            if response.status != 200:
                raise RuntimeError(f"LocalSend returned {response.status}: {payload[:200]!r}")
            return json.loads(payload) if payload else None
        information = request("GET", "info")
        assert information["alias"] == "Gaming Console", information["alias"]
        content = image.read_bytes()
        preparation = request("POST", "prepare-upload", json.dumps({
            "info": {"alias": "Gaming Console verification", "version": PROTOCOL_VERSION, "deviceType": "desktop", "fingerprint": hashlib.sha256(ssl.PEM_cert_to_DER_cert(certificate.read_text())).hexdigest(), "port": LOCALSEND_PORT, "protocol": "https"},
            "files": {"fixture": {"id": "fixture", "fileName": FIXTURE_FILENAME, "size": len(content), "fileType": "application/octet-stream", "sha256": hashlib.sha256(content).hexdigest()}},
        }))
        query = urllib.parse.urlencode({"sessionId": preparation["sessionId"], "fileId": "fixture", "token": preparation["files"]["fixture"]})
        request("POST", "upload?" + query, content, "application/octet-stream")
        connection.close()
        print(json.dumps({"filename": FIXTURE_FILENAME, "size": len(content), "sha256": hashlib.sha256(content).hexdigest(), "receiver": information["alias"]}))


if __name__ == "__main__":
    main()

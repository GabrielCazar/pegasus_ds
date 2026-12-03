"""Exercita persistência e o limiar Shamir em um servidor descartável."""
import base64
import json
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import ProxyHandler, Request, build_opener


ADDRESS = "http://127.0.0.1:18200"
LOOPBACK = build_opener(ProxyHandler({}))


def api(path, payload=None, token=None, expected=200):
    headers = {"Content-Type": "application/json"}
    if token:
        headers["X-Vault-Token"] = token
    data = json.dumps(payload).encode() if payload is not None else None
    request = Request(ADDRESS + "/v1/" + path, data=data, headers=headers,
                      method="PUT" if data is not None else "GET")
    try:
        with LOOPBACK.open(request, timeout=30) as response:
            if response.status != expected:
                raise RuntimeError(f"{path}: HTTP {response.status}")
            body = response.read()
            return json.loads(body) if body else None
    except HTTPError as error:
        if error.code != expected:
            raise RuntimeError(f"{path}: HTTP {error.code}") from None


def exercise(binary, config, storage):
    server = None

    def start():
        process = subprocess.Popen([binary, "server", "-config", str(config)])
        for _ in range(100):
            if process.poll() is not None:
                raise RuntimeError("OpenBao encerrou na inicialização")
            try:
                return process, api("sys/seal-status")
            except URLError:
                time.sleep(0.1)
        stop(process)
        raise RuntimeError("OpenBao indisponível após inicialização")

    def stop(process):
        process.terminate()
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()

    def unseal(share):
        return api("sys/unseal", {"key": share})

    try:
        server, status = start()
        assert not status["initialized"]
        initialized = api("sys/init", {"secret_shares": 2, "secret_threshold": 2})
        first, second = initialized["keys_base64"]
        admin = initialized["root_token"]
        assert unseal(first)["sealed"]
        assert not unseal(second)["sealed"]

        api("sys/mounts/transit", {"type": "transit"}, admin, expected=204)
        api("transit/keys/volume", {"type": "aes256-gcm96"}, admin)
        policy = 'path "transit/decrypt/volume" { capabilities = ["update"] }'
        api("sys/policies/acl/unlock", {"policy": policy}, admin, expected=204)
        token = api("auth/token/create", {
            "policies": ["unlock"], "no_default_policy": True, "ttl": "30m",
        }, admin)["auth"]["client_token"]
        plaintext = base64.b64encode(secrets.token_bytes(64)).decode()
        envelope = api("transit/encrypt/volume", {"plaintext": plaintext}, admin)["data"]["ciphertext"]
        stop(server)
        server = None
        saved = storage.with_name("offline-copy")
        shutil.copytree(storage, saved)
        storage.rename(storage.with_name("unavailable-original"))
        shutil.copytree(saved, storage)

        server, status = start()
        assert status["initialized"] and status["sealed"] and status["storage_type"] == "raft"
        assert status["t"] == 2 and status["n"] == 2
        partial = unseal(first)
        assert partial["sealed"] and partial["progress"] == 1
        duplicate = unseal(first)
        assert duplicate["sealed"] and duplicate["progress"] == 1
        api("transit/decrypt/volume", {"ciphertext": envelope}, token, expected=503)
        print("PASS_OPENBAO_ONE_SHARE_DENIED")
        assert not unseal(second)["sealed"]
        restored = api("transit/decrypt/volume", {"ciphertext": envelope}, token)
        assert restored["data"]["plaintext"] == plaintext
        print("PASS_OPENBAO_OFFLINE_COPY_RESTORE_2_OF_2")
    finally:
        if server is not None:
            stop(server)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="pegasus-openbao-") as directory:
        storage = Path(directory, "storage")
        storage.mkdir(mode=0o700)
        config = Path(directory, "lab.hcl")
        config.write_text(f"""
api_addr = "{ADDRESS}"
cluster_addr = "https://127.0.0.1:18201"
listener "tcp" {{
  address = "127.0.0.1:18200"
  tls_disable = true
}}
storage "raft" {{
  path = "{storage}"
}}
""")
        exercise(sys.argv[1], config, storage)

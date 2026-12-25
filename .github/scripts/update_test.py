"""Teste de atualização no CI: serve um latest.json local assinado com uma chave descartável,
abre o exe `trace` com EMM_UPDATE_NOW=1 e espera o arquivo alvo virar o conteúdo esperado.

uso: update_test.py <exe trace> <pacote> <chave do manifesto> <arquivo alvo> <conteúdo esperado>
"""
import functools, hashlib, http.server, json, os, shutil, subprocess, sys, tempfile, threading, time

exe, package, key, target, expected = sys.argv[1:]
work = tempfile.mkdtemp()
asset = os.path.join(work, "asset.bin")
shutil.copy(package, asset)

signer = ["cargo", "packager", "signer"]
keyfile = os.path.join(work, "key")
subprocess.run(signer + ["generate", "--ci", "--password", "ci", "--path", keyfile], check=True)
subprocess.run(signer + ["sign", "-k", keyfile, "--password", "ci", asset], check=True)

Handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=work)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
url = f"http://127.0.0.1:{server.server_port}"
with open(asset + ".sig") as sig, open(os.path.join(work, "latest.json"), "w") as out:
    json.dump({"version": "99.0.0", "platforms": {key: {"url": f"{url}/asset.bin", "signature": sig.read()}}}, out)


def digest(path):
    try:
        with open(path, "rb") as f:
            return hashlib.sha256(f.read()).hexdigest()
    except OSError:
        return None


want = digest(expected)
assert want and digest(target) != want, "o alvo precisa começar diferente do esperado"
with open(keyfile + ".pub") as pub:
    env = dict(os.environ, EMM_UPDATE_ENDPOINT=f"{url}/latest.json", EMM_UPDATE_PUBKEY=pub.read().strip(),
               EMM_UPDATE_NOW="1", SPIKE_LOG="1")
app = subprocess.Popen([exe], env=env)
deadline = time.time() + 180
while digest(target) != want:
    if time.time() > deadline:
        app.kill()
        sys.exit(f"atualização não trocou {target} em 180 s (exe: {app.poll()})")
    time.sleep(2)
print(f"atualização ok: {target}")

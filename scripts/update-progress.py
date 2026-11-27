"""Generate the standalone progress page from the roadmap and Cargo."""

import re
import subprocess
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    roadmap = (ROOT / "docs/IMPLEMENTATION_PHASES.md").read_text(encoding="utf-8")
    phases = re.findall(r"^## Fase (\d+) — ([^\n]+)\n(.*?)(?=^## |\Z)", roadmap, re.M | re.S)
    cards = []
    completed = total = 0
    for number, title, body in phases:
        tasks = re.findall(r"^- \[([ x])\] (.+(?:\n  .+)*)", body, re.M)
        done = sum(status == "x" for status, _ in tasks)
        completed += done
        total += len(tasks)
        items = []
        for status, description in tasks:
            state = "Registrada" if status == "x" else "Pendente"
            copy = escape(" ".join(description.split()))
            items.append(f'<li class="{state.lower()}"><small>{state}</small>{copy}</li>')
        cards.append(f"""<details class="phase" id="fase-{number}" open>
<summary><strong>Fase {number} · {escape(title)}</strong> <span>{done}/{len(tasks)}</span></summary>
<ul>{"".join(items)}</ul>
</details>""")
    if not total:
        raise SystemExit("Nenhuma tarefa encontrada no roadmap")

    tree = subprocess.check_output(
        ["cargo", "tree", "--locked", "--offline", "--workspace", "--all-features",
         "--target", "all", "--format", "{p}"], cwd=ROOT, text=True
    ).replace(f"{ROOT}/", "").rstrip()
    page = f"""<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Pegasus DS — mapa de progresso</title>
<style>
:root {{ color-scheme:dark; background:#10151d; color:#edf3f8; font:16px/1.5 system-ui,sans-serif; }}
* {{ box-sizing:border-box; }}
body {{ margin:0; background:radial-gradient(ellipse at 80% 0,#263b48,transparent 36rem); }}
main {{ width:min(94%,84rem); margin:auto; padding:3rem 0; }}
h1 {{ margin:0; font-size:clamp(2.4rem,6vw,4.6rem); line-height:1.1; }}
h2 {{ margin:1.6rem 0 .65rem; }}
p {{ color:#b8c8d7; }}
a {{ color:#9bdcff; }}
nav {{ display:flex; flex-wrap:wrap; gap:.5rem 1.2rem; }}
.completion,.phase,.dependency {{ background:#19222e; border:1px solid #344254; border-radius:12px; padding:1rem; }}
.completion {{ margin-top:1.7rem; }}
.completion h2 {{ margin:0; }}
progress {{ width:100%; accent-color:#67d5b5; }}
.map {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,30rem),1fr)); gap:.75rem; align-items:start; }}
summary {{ cursor:pointer; }}
summary span {{ float:right; color:#b8c8d7; margin-left:.5rem; }}
ul {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,13rem),1fr)); gap:.5rem; padding:0; margin:.8rem 0 0; list-style:none; }}
li {{ background:#202b38; border:1px solid #455668; border-radius:8px; padding:.65rem; overflow-wrap:anywhere; }}
.registrada {{ background:#17483e; border-color:#4aa990; }}
small {{ display:block; color:#ffcf8a; }}
.registrada small {{ color:#b1f2db; }}
pre {{ overflow:auto; }}
</style>
</head>
<body>
<main>
<header>
<h1>Pegasus DS</h1>
<p>Fases e tarefas do serviço de diretório e identidade para CarlIO OS.</p>
<nav aria-label="Navegação do painel">
<a href="#fases">Mapa de fases</a><a href="#dependencias">Dependências</a>
<a href="../../docs/IMPLEMENTATION_PHASES.md">Roadmap</a>
<a href="../../docs/OFFLINE_BUNDLE.md">Pacote offline e base CarlIO OS</a>
<a href="../../../progress/pegasus-fs.html">Painel do Pegasus FS</a>
<a href="../../../progress/index.html">Painel geral do Patmos</a>
</nav>
</header>
<section class="completion" aria-labelledby="completion">
<h2 id="completion">{completed} de {total} tarefas registradas · {completed / total:.0%}</h2>
<p>As marcações do roadmap incluem decisões de projeto e entregas de código. Cada fase tem critérios de saída próprios.</p>
<progress value="{completed}" max="{total}" aria-labelledby="completion"></progress>
</section>
<section id="fases">
<h2>Mapa de fases</h2>
<div class="map">{"".join(cards)}</div>
</section>
<section id="dependencias">
<h2>Árvore de dependências</h2>
<details class="dependency" open>
<summary>Workspace Cargo · todos os alvos e features</summary>
<pre>{escape(tree)}</pre>
<p><a href="../../docs/diagrams/dependencies.md">Pré-requisitos da base ao lançamento</a></p>
</details>
</section>
</main>
</body>
</html>
"""
    (ROOT / "progress/html/index.html").write_text(page, encoding="utf-8")


if __name__ == "__main__":
    main()

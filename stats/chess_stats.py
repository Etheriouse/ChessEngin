"""Parse des logs de recherche Rust et produit un tableau de bord HTML autonome.
Installation : pip install plotly
Utilisation : python chess_stats.py partie.log
"""

import argparse
import codecs
import csv
import html
import re
from pathlib import Path
from decimal import Decimal
from statistics import median

import plotly.graph_objects as go
from plotly.offline import get_plotlyjs

HEADER = re.compile(r'\bSEARCH\s+STATS\b', re.IGNORECASE)
ANSI = re.compile(r'\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b\[[0-?]*[ -/]*[@-~]')
FOOTER = re.compile(r'^\s*={5,}\s*$')
FIELD = re.compile(r'^\s*([^:]+?)\s*:\s*(.*?)\s*$')


def number(value):
    """Ex.: '557 402', '1.17 M', '2.05 Md', '52.42%' -> nombres.
    Les durées sont normalisées par parse_value selon le champ.
    """
    value = re.sub(r'\s+', '', value).replace(',', '.').replace('μ', 'µ')
    match = re.fullmatch(r'([+-]?\d+(?:\.\d+)?)([A-Za-zµ%]*)', value)
    if not match:
        return None
    n = Decimal(match[1])
    suffix = match[2]
    factors = {'': 1, 'k': 1e3, 'K': 1e3, 'M': 1e6,
               'Md': 1e9, 'B': 1e9, 'G': 1e9, '%': 1,
               'bytes': 1, 's': 1, 'ms': 1, 'us': 1, 'µs': 1,
               'ns': 1, 'MiB': 1, 'KiB': 1, 'GiB': 1}
    if suffix not in factors:
        return None
    n *= Decimal(str(factors[suffix]))
    return int(n) if n == n.to_integral_value() else float(n)


def parse_value(key, value):
    if key in {'Algorithm', 'Best move', 'TT pow'}:
        return value
    n = number(value)
    if n is None:
        return None
    suffix = re.sub(r'\s+', '', value).replace('μ', 'µ')
    if key == 'Search time':  # secondes
        for unit, factor in [('ms', 1e-3), ('us', 1e-6), ('µs', 1e-6), ('ns', 1e-9)]:
            if suffix.endswith(unit):
                return n * factor
    elif key == 'Time per node':  # microsecondes
        for unit, factor in [('ms', 1e3), ('us', 1), ('µs', 1), ('ns', 1e-3), ('s', 1e6)]:
            if suffix.endswith(unit):
                return n * factor
    elif key == 'TT memory':  # MiB
        if suffix.endswith('KiB'):
            return n / 1024
        if suffix.endswith('GiB'):
            return n * 1024
        if suffix.endswith('bytes'):
            return n / 1024**2
    return n


def read_log(log_path):
    """Lit les encodages usuels des journaux, y compris Windows PowerShell."""
    raw = Path(log_path).read_bytes()
    if raw.startswith((codecs.BOM_UTF32_LE, codecs.BOM_UTF32_BE)):
        encoding = 'utf-32'
    elif raw.startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE)):
        encoding = 'utf-16'
    elif raw.startswith(codecs.BOM_UTF8):
        encoding = 'utf-8-sig'
    else:
        sample = raw[:4096]
        if sample and sample.count(b'\x00') / len(sample) > 0.20:
            # UTF-16 sans BOM : les caractères ASCII révèlent l'ordre des octets.
            encoding = ('utf-16-le' if sample[1::2].count(b'\x00') >
                        sample[::2].count(b'\x00') else 'utf-16-be')
        else:
            try:
                return raw.decode('utf-8'), 'utf-8'
            except UnicodeDecodeError:
                encoding = 'cp1252'
    return raw.decode(encoding, errors='replace'), encoding


def clean_log(log_text):
    return ANSI.sub('', log_text).replace('\ufeff', '')


def parse_search_stats(log_text):
    """Un dictionnaire par bloc, dans l'ordre des recherches.

    Un bloc sans séparateur final est accepté si les champs principaux
    (profondeur, temps et total des nœuds) sont présents.
    """
    records, pending = [], {}
    current = None

    def finish():
        nonlocal current
        if current is not None and all(
            key in current for key in ('Search depth', 'Search time', 'Total nodes')
        ):
            current['Search #'] = len(records) + 1
            records.append(current)
        current = None

    for line in clean_log(log_text).splitlines():
        if HEADER.search(line) and ('=' in line or line.strip().upper() == 'SEARCH STATS'):
            finish()
            current = dict(pending)
            pending.clear()
            continue
        if current is not None and FOOTER.fullmatch(line):
            finish()
            continue
        field = FIELD.fullmatch(line)
        if not field:
            continue
        key, value = field.groups()
        if key in {'Depth reached', 'Depth completed'}:
            if current is not None:
                finish()
            pending[key] = parse_value(key, value)
        elif current is not None and key != 'INFO':
            parsed = parse_value(key, value)
            if parsed is not None:
                current[key] = parsed
    finish()
    return records


def plot_search_stats(records, output='chess_stats.html'):
    """Crée un dashboard HTML interactif utilisable hors connexion."""
    if not records:
        raise ValueError('Aucun bloc SEARCH STATS complet à afficher.')
    x = [r['Search #'] for r in records]
    moves = [r.get('Best move', '—') for r in records]
    figures = []

    def chart(title, keys, unit, *, logarithmic=False, zero=False):
        fig = go.Figure()
        for key in keys:
            y = [r.get(key) for r in records]
            if not any(isinstance(v, (int, float)) for v in y):
                continue
            fig.add_trace(go.Scatter(
                x=x, y=y, name=key, mode='lines+markers',
                customdata=moves, connectgaps=False,
                hovertemplate='%{fullData.name}: %{y:,.4g} ' + unit
                              + '<br>Coup: %{customdata}<extra></extra>',
            ))
        if not fig.data:
            return
        fig.update_layout(
            title=dict(text=title, x=0.02), template='plotly_white',
            height=330, margin=dict(l=65, r=25, t=55, b=55),
            xaxis=dict(title='Recherche / coup du moteur', dtick=max(1, len(x)//15)),
            yaxis=dict(title=unit, type='log' if logarithmic else 'linear'),
            legend=dict(orientation='h', y=1.02, x=0, yanchor='bottom'),
            hovermode='x unified',
        )
        # Le titre est au-dessus de la légende lorsque plusieurs séries existent.
        fig.update_layout(title_y=0.98, margin_t=80 if len(fig.data) > 1 else 55)
        if zero and not logarithmic:
            fig.update_yaxes(rangemode='tozero')
        if logarithmic:
            fig.update_layout(updatemenus=[dict(
                type='buttons', direction='right', x=1, xanchor='right',
                y=1.15, yanchor='top', buttons=[
                    dict(label='Log', method='relayout', args=[{'yaxis.type': 'log'}]),
                    dict(label='Linéaire', method='relayout', args=[{'yaxis.type': 'linear'}]),
                ])])
            fig.update_layout(margin_t=95)
        figures.append(fig)

    chart('Profondeur de recherche', ['Search depth', 'Depth reached'], 'plies', zero=True)
    chart('Temps de la profondeur affichée', ['Search time'], 's', zero=True)
    chart('Vitesse de recherche (NPS)', ['Nodes per second'], 'nœuds/s', logarithmic=True)
    chart('Temps moyen par nœud', ['Time per node'], 'µs', zero=True)
    chart('Nœuds explorés', ['Total nodes', 'Search nodes', 'Quiescence nodes'], 'nœuds', zero=True)
    chart('Quiescence : part des nœuds', ['Quiescence ratio'], '%', zero=True)
    chart('Quiescence : profondeur', ['Quiescence reached', 'Quiescence limit'], 'plies', zero=True)
    chart('Quiescence : limite atteinte', ['Quiescence max hit'], 'occurrences', zero=True)
    chart('Coupures alpha-bêta', ['Alpha cutoffs', 'Beta cutoffs', 'Total cutoffs'], 'coupures', zero=True)
    chart('Coupures / nœuds', ['Cutoffs / nodes'], '%', zero=True)
    chart('TT : consultations et résultats', ['TT probes', 'TT hits', 'TT misses'], 'opérations', zero=True)
    chart('TT : coupures et écritures', ['TT cutoffs', 'TT stores attempts'], 'opérations', zero=True)
    chart('TT : taux de succès', ['TT hit rate', 'TT cutoff / probes', 'TT cutoff / hits'], '%', zero=True)
    chart('TT : entrées', ['TT entries'], 'entrées', zero=True)
    chart('TT : mémoire', ['TT memory'], 'MiB', zero=True)

    def summary(key, fn, fmt):
        vals = [r[key] for r in records if isinstance(r.get(key), (int, float))]
        return fmt(fn(vals)) if vals else '—'

    metrics = [
        ('Recherches', str(len(records))),
        ('Profondeur max.', summary('Search depth', max, lambda n: str(n))),
        ('NPS médians', summary('Nodes per second', median, lambda n: f'{n/1e6:.2f} M')),
        ('TT hit rate médian', summary('TT hit rate', median, lambda n: f'{n:.2f} %')),
        ('Mémoire TT max.', summary('TT memory', max, lambda n: f'{n:.2f} MiB')),
    ]
    cards = ''.join(f'<div class="metric"><small>{html.escape(label)}</small><b>{html.escape(val)}</b></div>' for label, val in metrics)
    config = {'responsive': True, 'displaylogo': False, 'scrollZoom': True}
    charts = ''.join('<section>' + f.to_html(full_html=False, include_plotlyjs=False, config=config) + '</section>' for f in figures)
    page = f'''<!doctype html><html lang="fr"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Chess Engine — Search stats</title>
<script>{get_plotlyjs()}</script>
<style>
*{{box-sizing:border-box}} body{{margin:0;background:#f4f6f9;color:#192637;font:15px system-ui,sans-serif}} main{{max-width:1450px;margin:auto;padding:28px}} h1{{margin:0 0 6px;font-size:30px}} p{{line-height:1.55;color:#526174}} .metrics{{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:12px;margin:22px 0}} .metric,section{{background:#fff;border:1px solid #dfe5ec;border-radius:10px;padding:14px;min-width:0}} .metric small{{display:block;color:#526174}} .metric b{{display:block;font-size:24px;margin-top:8px}} .charts{{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px}} section{{padding:0 6px}} @media(max-width:850px){{.charts{{grid-template-columns:1fr}} main{{padding:14px}}}}
</style></head><body><main><h1>Chess Engine — Search stats</h1>
<p>Évolution au fil des recherches du moteur. Survole un point pour voir le coup associé ; clique sur une légende pour masquer une série.</p>
<div class="metrics">{cards}</div>
<p>Les valeurs sont celles du journal, pas un cumul des profondeurs. L'axe horizontal numérote les recherches, pas les tours complets blancs/noirs. Les compteurs abrégés (M, Md…) sont approximatifs. Les NPS sont affichés en échelle logarithmique par défaut pour garder les pics lisibles.</p>
<div class="charts">{charts}</div></main></body></html>'''
    output = Path(output)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(page, encoding='utf-8')
    return output


def export_csv(records, output):
    keys = ['Search #'] + list(dict.fromkeys(k for r in records for k in r if k != 'Search #'))
    with Path(output).open('w', encoding='utf-8', newline='') as f:
        writer = csv.DictWriter(f, fieldnames=keys)
        writer.writeheader()
        writer.writerows(records)


def analyze_game(log_path, output='chess_stats.html', csv_path=None):
    """Fonction principale : lit un fichier de log, produit le HTML et retourne les stats."""
    path = Path(log_path)
    text, encoding = read_log(path)
    records = parse_search_stats(text)
    if not records:
        headers = len(HEADER.findall(clean_log(text)))
        raise ValueError(
            f'Aucune recherche exploitable dans {path.resolve()} '
            f'({path.stat().st_size} octets, encodage {encoding}, '
            f'{headers} occurrence(s) de SEARCH STATS). '
            'Vérifie que le journal contient Search depth, Search time et Total nodes.'
        )
    print(f'Journal lu : {path.resolve()} (encodage {encoding})')
    plot_search_stats(records, output)
    if csv_path is not None:
        export_csv(records, csv_path)
    return records


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('log', help='Fichier de log du moteur')
    parser.add_argument('-o', '--output', default='chess_stats.html', help='Dashboard HTML')
    parser.add_argument('--csv', help='Export CSV facultatif')
    args = parser.parse_args()
    try:
        stats = analyze_game(args.log, args.output, args.csv)
    except (OSError, ValueError) as err:
        parser.exit(1, f'Erreur : {err}\n')
    print(f'{len(stats)} recherches analysées — {Path(args.output).resolve()}')

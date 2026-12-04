"""Draws the README figures, one before/after SVG per lint. Run from this directory: python3 figures.py"""
import math
from html import escape

STYLE = '''  <style>
    text { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; font-size: 13px; fill: #1f2328; }
    .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: 12px; }
    .small { font-size: 12px; }
    .code { font-size: 11px; }
    .muted { fill: #656d76; }
    .bold { font-weight: 600; }
    .canvas { fill: #ffffff; stroke: #d0d7de; }
    .panel { fill: #f6f8fa; }
    .mod { fill: #ffffff; stroke: #8c959f; stroke-width: 1.2; }
    .box { fill: none; stroke: #afb8c1; stroke-width: 1.2; }
    .private { fill: #ffffff; stroke: #8c959f; stroke-width: 1.2; stroke-dasharray: 4 3; }
    .tree { stroke: #afb8c1; stroke-width: 1.5; fill: none; }
    .edge { stroke: #57606a; stroke-width: 1.5; fill: none; }
    .thin { stroke: #8c959f; stroke-width: 1.2; fill: none; }
    .bad { stroke: #cf222e; stroke-width: 1.8; fill: none; }
    .good { stroke: #1a7f37; stroke-width: 2; fill: none; }
    .badtext { fill: #cf222e; }
    .goodtext { fill: #1a7f37; }
    .badbox { fill: #ffebe9; stroke: #cf222e; stroke-width: 1.2; }
    .goodbox { fill: #dafbe1; stroke: #1a7f37; stroke-width: 1.2; }
    .tip-n { fill: #57606a; } .tip-t { fill: #8c959f; } .tip-b { fill: #cf222e; } .tip-g { fill: #1a7f37; }
    @media (prefers-color-scheme: dark) {
      text { fill: #e6edf3; }
      .muted { fill: #8d96a0; }
      .canvas { fill: #0d1117; stroke: #30363d; }
      .panel { fill: #161b22; }
      .mod, .private { fill: #0d1117; stroke: #6e7681; }
      .box, .tree { stroke: #484f58; }
      .edge { stroke: #8d96a0; }
      .thin { stroke: #6e7681; }
      .bad { stroke: #f85149; }
      .good { stroke: #3fb950; }
      .badtext { fill: #f85149; }
      .goodtext { fill: #3fb950; }
      .badbox { fill: #3c1618; stroke: #f85149; }
      .goodbox { fill: #12261e; stroke: #3fb950; }
      .tip-n { fill: #8d96a0; } .tip-t { fill: #6e7681; } .tip-b { fill: #f85149; } .tip-g { fill: #3fb950; }
    }
  </style>
  <defs>
''' + ''.join(
    f'    <marker id="{k}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" class="tip-{k}"/></marker>\n'
    for k in 'ntbg') + '  </defs>\n'

HEIGHT = 320
FRAME = f'''  <rect class="canvas" x="0.5" y="0.5" width="799" height="{HEIGHT-1}" rx="8"/>
  <rect class="panel" x="10" y="10" width="380" height="{HEIGHT-20}" rx="6"/>
  <rect class="panel" x="410" y="10" width="380" height="{HEIGHT-20}" rx="6"/>
  <rect class="badbox" x="22" y="20" width="64" height="22" rx="11"/>
  <text class="bold small badtext" x="54" y="35" text-anchor="middle">Before</text>
  <rect class="goodbox" x="422" y="20" width="56" height="22" rx="11"/>
  <text class="bold small goodtext" x="450" y="35" text-anchor="middle">After</text>
'''

TEXT_CLASS = {'badbox': ' badtext', 'goodbox': ' goodtext'}


class Panel:
    """One side of a figure; coordinates are local to the left panel and shifted by `dx`."""

    def __init__(self, dx):
        self.dx = dx
        self.back = []
        self.front = []

    def node(self, x, y, label='', cls='mod', w=None, h=26):
        if w is None:
            w = len(label) * 7.3 + 20
        n = dict(x=x + self.dx, y=y, w=w, h=h)
        self.front.append(f'  <rect class="{cls}" x="{n["x"]-w/2:.1f}" y="{y-h/2:.1f}" width="{w:.1f}" height="{h}" rx="5"/>\n')
        if label:
            self.front.append(f'  <text class="mono{TEXT_CLASS.get(cls, "")}" x="{n["x"]:.1f}" y="{y+4}" text-anchor="middle">{escape(label)}</text>\n')
        return n

    def code(self, x, y, title, lines, cls='mod'):
        """A function, named in bold, over the lines of code that matter."""
        w = max(len(t) for t in [title, *lines]) * 7.0 + 20
        h = 22 + 15 * len(lines)
        n = dict(x=x + self.dx, y=y, w=w, h=h)
        top = y - h / 2
        self.front.append(f'  <rect class="{cls}" x="{n["x"]-w/2:.1f}" y="{top:.1f}" width="{w:.1f}" height="{h}" rx="5"/>\n')
        self.front.append(f'  <text class="mono bold{TEXT_CLASS.get(cls, "")}" x="{n["x"]:.1f}" y="{top+16:.1f}" text-anchor="middle">{escape(title)}</text>\n')
        for i, line in enumerate(lines):
            self.front.append(f'  <text class="mono code muted" x="{n["x"]:.1f}" y="{top+31+15*i:.1f}" text-anchor="middle">{escape(line)}</text>\n')
        return n

    def note(self, x, y, text, anchor='start'):
        self.front.append(f'  <text class="small muted" x="{x+self.dx}" y="{y}" text-anchor="{anchor}">{escape(text)}</text>\n')

    def box(self, x, y, w, h, label, cls='box'):
        """A module; `badbox` when the report names it."""
        self.back.append(f'  <rect class="{cls}" x="{x+self.dx}" y="{y}" width="{w}" height="{h}" rx="6"/>\n')
        self.back.append(f'  <text class="mono{TEXT_CLASS.get(cls, " muted")}" x="{x+self.dx+10}" y="{y+18}">{escape(label)}</text>\n')
        return dict(x=x + self.dx + w / 2, y=y + h / 2, w=w, h=h)

    def edge(self, a, b, kind='edge', via=None):
        """`kind`: edge, thin, bad, good (arrows) or tree (containment line)."""
        cx, cy = (via[0] + self.dx, via[1]) if via else (None, None)
        p0 = border(a, *(via and (cx, cy) or (b['x'], b['y'])), gap=1)
        p1 = border(b, *(via and (cx, cy) or (a['x'], a['y'])), gap=0 if kind == 'tree' else 3)
        d = f'M{p0[0]:.1f},{p0[1]:.1f} ' + (f'Q{cx},{cy} ' if via else 'L') + f'{p1[0]:.1f},{p1[1]:.1f}'
        marker = {'edge': 'n', 'thin': 't', 'bad': 'b', 'good': 'g'}.get(kind)
        tip = f' marker-end="url(#{marker})"' if marker else ''
        self.back.append(f'  <path class="{kind}" d="{d}"{tip}/>\n')

    def svg(self):
        return ''.join(self.back + self.front)


def border(n, tx, ty, gap):
    dx, dy = tx - n['x'], ty - n['y']
    hw, hh = n['w'] / 2 + gap, n['h'] / 2 + gap
    t = min(hw / abs(dx) if dx else math.inf, hh / abs(dy) if dy else math.inf)
    return n['x'] + dx * t, n['y'] + dy * t


def write(name, label, before, after):
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 {HEIGHT}" width="800" height="{HEIGHT}" role="img" aria-label="{label}">\n'
           + STYLE + FRAME + '  <!-- Before -->\n' + before.svg() + '  <!-- After -->\n' + after.svg() + '</svg>\n')
    open(name + '.svg', 'w').write(svg)


# Red fill marks what the report names: modules in module-cycle, things in tangle,
# fields in field-leak, shown functions in shallow-module. Each Before caption is
# the report; each After caption is the fix.

# module-cycle: kinds and socket use each other, though their things only form a
# chain listen -> Stream::new -> BACKLOG_MOST -> move BACKLOG_MOST to its user
b = Panel(0)
b.box(25, 70, 155, 215, 'kinds', 'badbox')
b.box(215, 70, 160, 215, 'socket', 'badbox')
new = b.code(102, 180, 'Stream::new', ['<= BACKLOG_MOST'])
listen, most = b.code(295, 125, 'listen()', ['Stream::new(..)']), b.node(295, 240, 'BACKLOG_MOST')
b.edge(listen, new)
b.edge(new, most)
b.note(375, 35, '2 modules use each other in a circle', 'end')
a = Panel(400)
a.box(25, 70, 155, 215, 'kinds')
a.box(215, 70, 160, 215, 'socket')
new, most = a.code(102, 150, 'Stream::new', ['<= BACKLOG_MOST']), a.node(102, 240, 'BACKLOG_MOST', 'goodbox')
listen = a.code(295, 125, 'listen()', ['Stream::new(..)'])
a.edge(listen, new, 'good')
a.edge(new, most, 'thin')
a.note(375, 35, 'BACKLOG_MOST moved to where it is used', 'end')
write('module-cycle', 'module-cycle: before, modules kinds and socket use each other, though listen, Stream::new and BACKLOG_MOST only form a chain; after, BACKLOG_MOST moves into kinds and only socket uses kinds', b, a)

# tangle: Tasks and Timers know each other across kernel and its child timers,
# with no module cycle -> tick in kernel calls both (variants lifted, lifted_untied)
def kernel(p):
    p.box(25, 60, 350, 235, 'kernel')
    p.box(190, 100, 178, 175, 'timers')
b = Panel(0)
kernel(b)
tasks = b.code(105, 215, 'Tasks', ['timers.arm(id, 10)'], 'badbox')
timers = b.code(279, 200, 'Timers', ['tasks.wake(id)'], 'badbox')
b.edge(tasks, timers, 'bad', via=(192, 145))
b.edge(timers, tasks, 'bad', via=(192, 278))
b.note(375, 35, '2 things know each other, across 2 modules', 'end')
a = Panel(400)
kernel(a)
tick = a.code(105, 112, 'tick()', ['timers.fire(now)', 'tasks.wake(id)'], 'goodbox')
tasks = a.code(105, 225, 'Tasks', ['timers.arm(id, 10)'])
timers = a.code(279, 200, 'Timers', ['fire(now) -> Vec<u32>'])
a.edge(tick, tasks, 'good')
a.edge(tick, timers, 'good')
a.edge(tasks, timers, 'thin')
a.note(375, 35, 'Timers no longer knows Tasks', 'end')
write('tangle', 'tangle: before, Tasks in kernel and Timers in its child module timers know each other, with no module cycle; after, tick in kernel calls both and Timers no longer knows Tasks', b, a)

# field-leak: the sched functions work on RunQueue's fields -> they call RunQueue's methods
def sched(p, code):
    p.box(18, 52, 174, 134, 'sched::policy')
    p.box(18, 192, 174, 106, 'sched::report')
    return [p.code(105, y, name, lines) for y, (name, lines) in zip((98, 154, 234, 276), code)]
b = Panel(0)
admit, next_, backlog, drained = sched(b, [('admit', ['items.push(task)']),
                                           ('next', ['items.get(head)', 'head += 1']),
                                           ('backlog', ['items.len() - head']),
                                           ('drained', ['head == items.len()'])])
b.box(222, 52, 155, 246, 'RunQueue')
items, head = b.node(300, 125, 'items', 'badbox'), b.node(300, 214, 'head', 'badbox')
b.node(300, 268, 'limit', 'private')
for s_ in (admit, next_, backlog):
    b.edge(s_, items, 'bad')
b.edge(drained, items, 'bad', via=(212, 262))
b.edge(next_, head, 'bad')
for s_ in (backlog, drained):
    b.edge(s_, head, 'thin')
b.note(375, 35, 'grey: a read, no leak', 'end')
a = Panel(400)
admit, next_, backlog, drained = sched(a, [('admit', ['queue.push(task)']),
                                           ('next', ['queue.pop()']),
                                           ('backlog', ['queue.backlog()']),
                                           ('drained', ['queue.backlog() == 0'])])
a.box(207, 52, 170, 246, 'RunQueue')
push, pop, back = a.node(256, 110, 'push()', 'goodbox'), a.node(256, 175, 'pop()', 'goodbox'), a.node(256, 245, 'backlog()', 'goodbox')
limit, items, head = a.node(343, 95, 'limit', 'private'), a.node(343, 175, 'items', 'private'), a.node(343, 255, 'head', 'private')
for s_, t in [(admit, push), (next_, pop), (backlog, back), (drained, back)]:
    a.edge(s_, t, 'good')
for s_, t in [(push, items), (push, limit), (pop, items), (pop, head), (back, items), (back, head)]:
    a.edge(s_, t, 'thin')
write('field-leak', 'field-leak: before, functions in sched push to, index and bump the items and head of RunQueue; after, they call push, pop and backlog, and only RunQueue works on its fields', b, a)

# shallow-module: one type that shows most of its functions -> a few entry points over hidden ones
STORE = ['new', 'insert', 'get', 'remove', 'contains', 'room', 'is_full', 'total', 'largest']
TABLE = ['new', 'count', 'put', 'find', 'value', 'take']
def store(p):
    p.box(108, 55, 270, 242, 'store')
    p.box(282, 80, 88, 210, 'Table')
    for i, f in enumerate(TABLE):
        p.node(326, 118 + 30 * i, f, 'private', w=58, h=20)
b = Panel(0)
store(b)
app = b.node(55, 175, 'app')
b.note(196, 92, 'Store', 'middle')
shown = [b.node(196, 104 + 22 * i, f'{f}()', 'badbox', w=96, h=18) for i, f in enumerate(STORE)]
for t in shown:
    b.edge(app, t, 'bad', via=(125, t['y']))
b.note(375, 35, 'store shows 9 of its 15 functions', 'end')
a = Panel(400)
store(a)
app = a.node(55, 140, 'app')
a.note(196, 92, 'Store', 'middle')
entry = [a.node(196, 110 + 30 * i, f'{f}()', 'goodbox', w=96, h=20) for i, f in enumerate(['new', 'load', 'summary'])]
for i, f in enumerate(STORE[1:]):
    a.node(160 + 72 * (i % 2), 205 + 24 * (i // 2), f, 'private', w=66, h=19)
for t in entry:
    a.edge(app, t, 'good')
a.note(375, 35, 'store shows 3 of its 15 functions', 'end')
write('shallow-module', 'shallow-module: before, app calls 9 of the 15 functions of store; after, it calls new, load and summary, and the rest are hidden behind them', b, a)

# Proposed lints. Same frame and palette; written under lint-overview/.
def proposed(name, label, before, after):
    write('lint-overview/' + name, label, before, after)

# pass-through-chain: run -> dispatch -> parse, where dispatch only forwards -> run calls parse
b = Panel(0)
run = b.code(200, 90, 'run()', ['dispatch(args)'])
dispatch = b.code(200, 175, 'dispatch()', ['parse(args)'], 'badbox')
parse = b.code(200, 260, 'parse()', ['the real work'])
b.edge(run, dispatch)
b.edge(dispatch, parse, 'bad')
b.note(375, 35, 'dispatch only forwards the call', 'end')
a = Panel(400)
run = a.code(200, 110, 'run()', ['parse(args)'], 'goodbox')
parse = a.code(200, 235, 'parse()', ['the real work'])
a.edge(run, parse, 'good')
a.note(375, 35, 'run calls parse directly', 'end')
proposed('pass-through-chain', 'pass-through-chain: before, run calls dispatch, which only forwards to parse; after, run calls parse directly', b, a)

# thin-wrapper: every method of Cache forwards to Map -> app uses the Map itself
METHODS = ['get', 'set', 'has', 'clear']
def map_box(p):
    p.box(225, 60, 150, 235, 'Map')
    return [p.node(300, 115 + 50 * i, f'{m}()', w=80) for i, m in enumerate(METHODS)]
b = Panel(0)
b.box(25, 60, 170, 235, 'Cache')
inner = map_box(b)
for i, m in enumerate(METHODS):
    b.edge(b.node(110, 115 + 50 * i, f'{m}()', 'badbox', w=80), inner[i], 'bad')
b.note(375, 35, '4 of 4 methods only forward to Map', 'end')
a = Panel(400)
inner = map_box(a)
app = a.code(110, 175, 'app', ['cache = new Map()', 'cache.get(key)'], 'goodbox')
for t in inner[:2]:
    a.edge(app, t, 'good')
a.note(375, 35, 'app uses Map directly', 'end')
proposed('thin-wrapper', 'thin-wrapper: before, get, set, has and clear of Cache only forward to the same methods of Map; after, app creates a Map and calls it directly', b, a)

# tramp-data: trace_id rides through decode and route untouched -> handle gives it to send
b = Panel(0)
chain = [b.node(200, 90 + 62 * i, label, cls, w=200) for i, (label, cls) in enumerate([
    ('handle(raw, trace_id)', 'mod'), ('decode(raw, trace_id)', 'badbox'),
    ('route(msg, trace_id)', 'badbox'), ('send(msg, trace_id)', 'mod')])]
for s_, t in zip(chain, chain[1:]):
    b.edge(s_, t, 'bad')
b.note(375, 35, 'decode and route only pass trace_id along', 'end')
a = Panel(400)
handle = a.code(120, 175, 'handle()', ['msg = decode(raw)', 'out = route(msg)', 'send(out, trace_id)'], 'goodbox')
decode, route, send = (a.node(305, y, label, w=w) for y, label, w in [(110, 'decode(raw)', 110), (175, 'route(msg)', 110), (240, 'send(trace_id)', 130)])
a.edge(handle, decode, 'thin')
a.edge(handle, route, 'thin')
a.edge(handle, send, 'good')
a.note(375, 35, 'handle passes trace_id to send itself', 'end')
proposed('tramp-data', 'tramp-data: before, trace_id passes untouched through decode and route on its way to send; after, handle passes trace_id to send directly', b, a)

# boolean-trap: three positional booleans -> named flags in an options object
b = Panel(0)
call = b.code(200, 110, 'main()', ['render(data, true, false, true)'], 'badbox')
render = b.node(200, 235, 'render(data, cache, trace, pretty)')
b.edge(call, render, 'bad')
b.note(375, 35, '3 positional booleans in one call', 'end')
a = Panel(400)
call = a.code(200, 115, 'main()', ['render(data, { cache: true,', 'trace: false, pretty: true })'], 'goodbox')
render = a.node(200, 240, 'render(data, opts: RenderOptions)')
a.edge(call, render, 'good')
a.note(375, 35, 'each flag is named at the call', 'end')
proposed('boolean-trap', 'boolean-trap: before, main calls render with three positional booleans; after, it passes an options object that names cache, trace and pretty', b, a)

# junk-drawer: one utils module of unrelated helpers -> modules grouped by responsibility
HELPERS = ['parse', 'open', 'draw', 'resize', 'retry', 'hash', 'sign', 'notify', 'clock']
b = Panel(0)
b.box(25, 60, 350, 235, 'utils', 'badbox')
for i, f in enumerate(HELPERS):
    b.node(95 + 105 * (i % 3), 125 + 60 * (i // 3), f'{f}()', w=90)
b.note(375, 35, '9 helpers with nothing in common', 'end')
a = Panel(400)
GROUPS = [('io', ['parse', 'open']), ('render', ['draw', 'resize']),
          ('crypto', ['hash', 'sign']), ('jobs', ['retry', 'notify', 'clock'])]
for k, (mod, fs) in enumerate(GROUPS):
    x0, y0 = 25 + 185 * (k % 2), 60 + 125 * (k // 2)
    a.box(x0, y0, 165, 110, mod, 'goodbox')
    for i, f in enumerate(fs):
        a.node(x0 + 44 + 77 * (i % 2), y0 + 50 + 34 * (i // 2), f'{f}()', w=70, h=22)
a.note(375, 35, 'each module has one job', 'end')
proposed('junk-drawer', 'junk-drawer: before, utils holds nine unrelated helpers; after, they are grouped into io, render, crypto and jobs', b, a)

# feature-envy: Pricing.total reads four fields of Order -> Order.total, called by checkout
FIELDS = ['items', 'tax', 'shipping', 'discount']
b = Panel(0)
b.box(25, 60, 170, 235, 'pricing')
b.box(215, 60, 160, 235, 'Order')
total = b.code(110, 180, 'total(order)', [f'order.{f}' for f in FIELDS], 'badbox')
for i, f in enumerate(FIELDS):
    b.edge(total, b.node(295, 110 + 55 * i, f, w=100), 'bad')
b.note(375, 35, 'total uses Order more than pricing', 'end')
a = Panel(400)
a.box(25, 60, 170, 235, 'pricing')
a.box(215, 60, 160, 235, 'Order')
checkout = a.code(110, 180, 'checkout()', ['order.total()'])
total = a.node(295, 120, 'total()', 'goodbox', w=100)
a.edge(checkout, total, 'good')
for i, f in enumerate(FIELDS):
    a.edge(total, a.node(255 + 80 * (i % 2), 205 + 55 * (i // 2), f, 'private', w=72, h=24), 'thin')
a.note(375, 35, 'total moved to the data it reads', 'end')
proposed('feature-envy', 'feature-envy: before, total in pricing reads the items, tax, shipping and discount of Order; after, total moves into Order and checkout calls it', b, a)

# speculative-abstraction: report -> trait Storage <- DiskStorage, the only impl -> report uses DiskStorage
b = Panel(0)
report = b.code(110, 175, 'report()', ['storage.save(rows)'])
storage = b.node(295, 110, 'trait Storage', 'badbox', w=130)
disk = b.node(295, 240, 'DiskStorage', w=130)
b.edge(report, storage)
b.edge(disk, storage, 'thin')
b.note(375, 35, 'Storage has 1 implementation', 'end')
a = Panel(400)
report = a.code(110, 175, 'report()', ['disk.save(rows)'])
disk = a.node(295, 175, 'DiskStorage', 'goodbox', w=130)
a.edge(report, disk, 'good')
a.note(375, 35, 'report uses DiskStorage directly', 'end')
proposed('speculative-abstraction', 'speculative-abstraction: before, report calls the Storage interface, whose only implementation is DiskStorage; after, report calls DiskStorage directly', b, a)

# structural-clone: the same body in csv.py and tsv.py -> one normalize in rows.py
BODY = ['strip, dedupe, sort']
b = Panel(0)
b.box(25, 60, 350, 110, 'csv.py')
b.box(25, 185, 350, 110, 'tsv.py')
b.code(200, 125, 'normalize_rows(rows)', BODY, 'badbox')
b.code(200, 250, 'normalize_items(items)', BODY, 'badbox')
b.note(375, 35, '2 functions with the same body', 'end')
a = Panel(400)
a.box(25, 60, 165, 100, 'csv.py')
a.box(210, 60, 165, 100, 'tsv.py')
a.box(25, 185, 350, 110, 'rows.py')
norm = a.code(200, 250, 'normalize(rows)', BODY, 'goodbox')
for x, f in [(107, 'load_csv()'), (292, 'load_tsv()')]:
    a.edge(a.node(x, 120, f, w=110), norm, 'good')
a.note(375, 35, 'one function, used by both files', 'end')
proposed('structural-clone', 'structural-clone: before, normalize_rows in csv.py and normalize_items in tsv.py have the same body; after, both files call normalize in rows.py', b, a)

# swallowed-error: load logs the error and carries on -> the error reaches main
b = Panel(0)
main = b.node(130, 85, 'main()', w=90)
load = b.code(130, 185, 'load()', ['try: read(path)', 'except Exception:', 'log.exception(..)'], 'badbox')
read, log = b.node(310, 140, 'read()', w=90), b.node(310, 240, 'log', w=90)
b.edge(main, load)
b.edge(load, read, 'thin')
b.edge(load, log, 'bad')
b.note(375, 35, 'the error stops at a log line', 'end')
a = Panel(400)
main = a.node(130, 85, 'main()', w=90)
load = a.code(130, 185, 'load()', ['return read(path)'], 'goodbox')
read = a.node(310, 185, 'read()', w=90)
a.edge(main, load)
a.edge(load, read, 'thin')
a.edge(load, main, 'good', via=(40, 135))
a.note(40, 135, 'error', 'end')
a.note(375, 35, 'the error reaches main', 'end')
proposed('swallowed-error', 'swallowed-error: before, load catches every error from read and only logs it; after, load returns what read returns and the error reaches main', b, a)

# silent-fallback: rows returns [] on OSError -> it raises ReadError from the cause
b = Panel(0)
report = b.node(140, 80, 'report()', w=100)
rows = b.code(140, 180, 'rows()', ['try: return read_rows(path)', 'except OSError:', 'return []'], 'badbox')
empty = b.node(140, 275, '[]', 'badbox', w=60)
b.edge(report, rows)
b.edge(rows, b.node(320, 180, 'read_rows()', w=100), 'thin')
b.edge(rows, empty, 'bad')
b.note(375, 35, 'an empty list hides the failure', 'end')
a = Panel(400)
report = a.node(140, 80, 'report()', w=100)
rows = a.code(140, 180, 'rows()', ['try: return read_rows(path)', 'except OSError as cause:', 'raise ReadError(path) from cause'], 'goodbox')
error = a.node(140, 275, 'ReadError', 'goodbox', w=100)
a.edge(report, rows)
a.edge(rows, a.node(330, 180, 'read_rows()', w=96), 'thin')
a.edge(rows, error, 'good')
a.note(375, 35, 'ReadError keeps the cause', 'end')
proposed('silent-fallback', 'silent-fallback: before, rows returns an empty list when reading fails; after, it raises ReadError from the original OSError', b, a)

# parrot-comment: the comment repeats the line -> it states the constraint
b = Panel(0)
b.code(200, 175, 'enqueue(event)', ['# Append event to queue.', 'queue.append(event)'], 'badbox')
b.note(375, 35, 'the comment says what the line says', 'end')
a = Panel(400)
a.code(200, 175, 'enqueue(event)', ['# Replay must preserve arrival order.', 'queue.append(event)'], 'goodbox')
a.note(375, 35, 'the comment says why', 'end')
proposed('parrot-comment', 'parrot-comment: before, the comment above queue.append restates it; after, the comment says replay must preserve arrival order', b, a)

# hollow-test: test_port asserts True -> it asserts what parse_port returns
def ports(p):
    p.box(22, 60, 196, 235, 'tests')
    p.box(238, 60, 137, 235, 'ports')
    return p.node(306, 175, 'parse_port()', w=112)
b = Panel(0)
ports(b)
b.code(120, 175, 'test_port()', ['assert True'], 'badbox')
b.note(375, 35, 'test_port never calls parse_port', 'end')
a = Panel(400)
parse_port = ports(a)
test = a.code(120, 175, 'test_port()', ['port = parse_port("443")', 'assert port == 443'], 'goodbox')
a.edge(test, parse_port, 'good')
a.note(375, 35, 'test_port checks parse_port', 'end')
proposed('hollow-test', 'hollow-test: before, test_port asserts True and never calls parse_port; after, it asserts that parse_port returns 443', b, a)

# verification: one figure, no before/after
v = Panel(0)
corpus = v.code(140, 110, 'test corpus', ['Rust · Go · Python · TS/JS', 'expect: and clean: markers'])
cli = v.code(140, 245, 'deslop-please', ['--json'])
verifier = v.code(430, 175, 'marker verifier', ['matches markers', 'to diagnostics'], 'goodbox')
out = v.code(670, 175, 'report', ['misses', 'false positives', 'unmarked findings'])
v.edge(corpus, cli, 'thin')
v.edge(corpus, verifier)
v.edge(cli, verifier)
v.edge(verifier, out)
v.note(785, 35, 'the corpus checks each lint in all four frontends', 'end')
label = 'verification: the marker verifier compares the expect and clean markers of the test corpus with the JSON diagnostics of deslop-please and reports misses, false positives and unmarked findings'
open('lint-overview/verification.svg', 'w').write(
    f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 {HEIGHT}" width="800" height="{HEIGHT}" role="img" aria-label="{label}">\n'
    + STYLE + f'  <rect class="canvas" x="0.5" y="0.5" width="799" height="{HEIGHT-1}" rx="8"/>\n'
    + f'  <rect class="panel" x="10" y="10" width="780" height="{HEIGHT-20}" rx="6"/>\n' + v.svg() + '</svg>\n')

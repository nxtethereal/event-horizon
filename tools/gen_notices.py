#!/usr/bin/env python3
"""Writes dist/THIRD-PARTY-NOTICES.txt: everything compiled into or shipped with Event Horizon, with licences.
Crate data comes from `cargo metadata` for the Windows target; licence texts from the crates' own files."""
import json, subprocess, hashlib, os, re, glob, sys
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OPENMOUSE = os.environ.get('OPENMOUSE', os.path.join(ROOT, '..', 'openmouse'))   # a checkout of OpenMouse-Project/openmouse
os.makedirs(f'{ROOT}/dist', exist_ok=True)
meta = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-gnu'], cwd=ROOT, capture_output=True, text=True).stdout)
ids = {n['id'] for n in meta['resolve']['nodes']}
pk = sorted([p for p in meta['packages'] if p['id'] in ids and p['source']], key=lambda p: (p['name'].lower(), p['version']))

out = []
w = out.append
w('EVENT HORIZON - THIRD-PARTY NOTICES')
w('===================================')
w('')
w('Event Horizon is copyright EtherealAim and licensed under the GNU Affero General Public License, version 3 or')
w('later (see LICENSE.txt). It is built from, and ships with, the work of others listed here. Thank you to all of them.')
w('')
w('1. OpenMouse control panel')
w('--------------------------')
w('The panel on Mouse > OpenMouse is OpenMouse 2.0.0 (commit 6891b93), built unmodified from its source with')
w('analytics left unconfigured. Copyright (c) the OpenMouse Project. Licensed AGPL-3.0-or-later, the same licence')
w('as this program (LICENSE.txt). Source: https://github.com/OpenMouse-Project/openmouse')
w('')
w('The panel carries these JavaScript packages:')
pj = json.load(open(f'{OPENMOUSE}/package.json'))
for name in sorted(pj.get('dependencies', {})):
    try:
        d = json.load(open(f'{OPENMOUSE}/node_modules/{name}/package.json'))
        lic = d.get('license') or 'see package'
        repo = d.get('repository'); repo = repo.get('url') if isinstance(repo, dict) else (repo or '')
        w(f'  {name} {d.get("version","")}  -  {lic}  {repo}')
    except Exception as e:
        w(f'  {name}  -  see its package')
w('')
w('2. OpenMouse Bridge (HID link)')
w('------------------------------')
w('crates/omlink/src/hid.rs is src/hid.rs of OpenMouse Bridge 1.0.5, used under the MIT licence its package')
w('declares. Copyright (c) the OpenMouse Project. Source: https://github.com/OpenMouse-Project/OpenMouse-Bridge')
w('')
w('  Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated')
w('  documentation files (the "Software"), to deal in the Software without restriction, including without limitation')
w('  the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and')
w('  to permit persons to whom the Software is furnished to do so, subject to the following conditions:')
w('')
w('  The above copyright notice and this permission notice shall be included in all copies or substantial portions')
w('  of the Software.')
w('')
w('  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO')
w('  THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE')
w('  AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF')
w('  CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER')
w('  DEALINGS IN THE SOFTWARE.')
w('')
w('3. Microsoft WebView2 loader')
w('----------------------------')
w('WebView2Loader.dll, shipped next to the program, is part of the Microsoft WebView2 SDK (package')
w('Microsoft.Web.WebView2, LICENSE.txt in that package), taken from the webview2-com-sys crate.')
w('')
w('  Copyright (C) Microsoft Corporation. All rights reserved.')
w('')
w('  Redistribution and use in source and binary forms, with or without modification, are permitted provided that')
w('  the following conditions are met:')
w('')
w('     * Redistributions of source code must retain the above copyright notice, this list of conditions and the')
w('       following disclaimer.')
w('     * Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the')
w('       following disclaimer in the documentation and/or other materials provided with the distribution.')
w('     * The name of Microsoft Corporation, or the names of its contributors may not be used to endorse or promote')
w('       products derived from this software without specific prior written permission.')
w('')
w('  THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED')
w('  WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A')
w('  PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY')
w('  DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,')
w('  PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER')
w('  CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR')
w('  OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.')
w('')
w('4. Fonts compiled in with egui')
w('------------------------------')
w('egui carries fallback fonts that are compiled into the program: Ubuntu Light (Ubuntu Font Licence 1.0),')
w('Hack (MIT, with Bitstream Vera terms), Noto Emoji (SIL Open Font License 1.1) and emoji-icon-font (MIT).')
w('Their licence texts are reproduced at the end of this file. On Windows the app draws its text with Segoe UI')
w('from the Windows installation, which is not shipped with it.')
w('')
w(f'5. Rust crates ({len(pk)})')
w('------------------')
w('Compiled into EventHorizon.exe. Where a crate offers a choice of licences, any one of them applies.')
w('')
for p in pk:
    w(f'  {p["name"]} {p["version"]}  -  {p.get("license") or "see crate"}  {p.get("repository") or ""}')
w('')

# licence texts: every LICENSE-like file from each crate, identical texts shown once
texts = {}
def norm(t): return re.sub(r'\s+', ' ', t).strip()
for p in pk:
    d = os.path.dirname(p['manifest_path'])
    found = [f for f in sorted(glob.glob(d + '/*')) if os.path.isfile(f) and re.match(r'(?i)^(licen[sc]e|copying|notice|unlicense|copyright)', os.path.basename(f)) and os.path.getsize(f) < 60000]
    for f in found:
        try: t = open(f, encoding='utf-8', errors='replace').read().replace('\r\n', '\n').strip()
        except Exception: continue
        if not t: continue
        k = hashlib.sha1(norm(t).encode()).hexdigest()
        texts.setdefault(k, {'text': t, 'crates': [], 'name': os.path.basename(f)})
        label = f'{p["name"]} {p["version"]}'
        if label not in texts[k]['crates']: texts[k]['crates'].append(label)
fonts = glob.glob(os.path.expanduser('~/.cargo/registry/src/*/epaint_default_fonts-*/fonts/*.txt'))
for f in sorted(fonts):
    t = open(f, encoding='utf-8', errors='replace').read().replace('\r\n', '\n').strip()
    texts[hashlib.sha1(norm(t).encode()).hexdigest()] = {'text': t, 'crates': ['fonts compiled in with egui: ' + os.path.basename(f)], 'name': os.path.basename(f)}
w('6. Licence texts')
w('----------------')
w('As shipped inside the crates and font packages above. Each text is shown once, with what it applies to.')
for k, v in sorted(texts.items(), key=lambda kv: (-len(kv[1]['crates']), kv[1]['crates'][0].lower())):
    w('')
    w('=' * 100)
    crates = v['crates']
    line = 'Applies to: ' + ', '.join(crates)
    # wrap the list of names
    cur = ''
    for word in line.split(' '):
        if len(cur) + len(word) + 1 > 100: w(cur); cur = '  ' + word
        else: cur = (cur + ' ' + word) if cur else word
    if cur: w(cur)
    w('-' * 100)
    w(v['text'])
open(f'{ROOT}/dist/THIRD-PARTY-NOTICES.txt', 'w', encoding='utf-8', newline='\r\n').write('\n'.join(out) + '\n')
lic = open(f'{OPENMOUSE}/LICENSE', encoding='utf-8').read()
open(f'{ROOT}/LICENSE', 'w', encoding='utf-8', newline='\n').write(lic)
open(f'{ROOT}/dist/LICENSE.txt', 'w', encoding='utf-8', newline='\r\n').write(lic.replace('\r\n', '\n'))
missing = [f'{p["name"]} {p["version"]}' for p in pk if not any(f'{p["name"]} {p["version"]}' in v['crates'] for v in texts.values())]
print(len(pk), 'crates;', len(texts), 'distinct licence texts;', len(missing), 'crates ship no licence file:', ', '.join(missing[:12]))

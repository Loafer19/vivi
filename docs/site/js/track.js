// Umami events for viviplayer.app (Umami itself is loaded by the tag in <head>; visitors with
// Do Not Track are not counted, because the tag keeps data-do-not-track="true"). Every call is a
// no-op when window.umami is missing, e.g. when an ad blocker stops the script.
//   download      {os, arch, asset, source}  clicks on release files and the releases page
//   install-copy  {method, action}           Copy buttons of install / update / uninstall commands
//   outbound      {to, url, source}          links to GitHub and plugins.viviplayer.app
//   link-copy     {source}                   "Copy link" in the mobile note
(() => {
  const track = (name, data) => {
    try {
      if (window.umami && typeof window.umami.track === 'function') {
        window.umami.track(name, data);
      }
    } catch {
      // Analytics must never break a click.
    }
  };

  const ua = navigator.userAgent;
  const os = /Windows/.test(ua) ? 'windows'
    : /Android/.test(ua) ? 'android'
    : /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1) ? 'ios'
    : /Mac OS X|Macintosh/.test(ua) ? 'mac'
    : /Linux|X11|CrOS/.test(ua) ? 'linux'
    : 'other';
  let arch = /aarch64|arm64|armv8/i.test(ua) ? 'arm64' : 'x64';
  if (navigator.userAgentData && navigator.userAgentData.getHighEntropyValues) {
    navigator.userAgentData.getHighEntropyValues(['architecture', 'bitness']).then((v) => {
      if (v.architecture === 'arm' && v.bitness !== '32') arch = 'arm64';
    }).catch(() => {});
  }

  const page = (location.pathname.split('/').pop() || 'index.html').replace(/\.html$/, '') || 'index';

  function assetOf(href) {
    const file = decodeURIComponent(href.split(/[?#]/)[0].split('/').pop() || '');
    return /\.(exe|zip|gz|AppImage|flatpak)$/i.test(file) ? file : 'releases-page';
  }

  function assetOs(asset) {
    if (/windows/.test(asset)) return 'windows';
    if (/linux/.test(asset)) return 'linux';
    if (/macos/.test(asset)) return 'mac';
    return os;
  }

  function assetArch(asset) {
    if (/arm64|aarch64/.test(asset)) return 'arm64';
    if (/x64|x86_64/.test(asset)) return 'x64';
    if (/macos/.test(asset)) return 'arm64';
    return arch;
  }

  // Install method of a Copy button, from the command itself and the heading of its block.
  function methodOf(button) {
    if (actionOf(button) === 'source') return 'source';
    const code = button.nextElementSibling ? button.nextElementSibling.textContent.toLowerCase() : '';
    const way = button.closest('.way');
    const heading = way && way.querySelector('h3') ? way.querySelector('h3').textContent.toLowerCase() : '';
    if (/\bwinget\b/.test(code)) return 'winget';
    if (/\bscoop\b/.test(code)) return 'scoop';
    if (/\bflatpak\b/.test(code)) return 'flatpak';
    if (code.includes('install.sh')) return 'install.sh';
    if (heading.includes('arch') || code.includes('makepkg') || code.includes('pacman')) return 'aur';
    if (code.includes('appimage')) return 'appimage';
    if (code.includes('unins000') || code.includes('setup.exe') || /invoke-webrequest.*\$f/.test(code)) return 'windows-installer';
    if (code.includes('vivi.zip') || code.includes('windows-*')) return 'windows-portable';
    if (code.includes('vivi.app') || code.includes('macos')) return 'macos-zip';
    if (code.includes('cargo ') || code.includes('rustup') || code.includes('apt install') || code.includes('brew ')) return 'source';
    if (code.includes('.config/vivi')) return 'settings';
    return 'other';
  }

  function actionOf(button) {
    const panel = button.closest('[role=tabpanel]');
    return panel ? panel.id.replace(/^g-/, '') : 'install';
  }

  document.addEventListener('click', (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (!target) return;

    const copy = target.closest('button.copy');
    if (copy) {
      track('install-copy', { method: methodOf(copy), action: actionOf(copy) });
      return;
    }

    const link = target.closest('a[href]');
    if (!link) return;
    const href = link.href;
    const source = link.dataset.dl || (link.closest('header.nav') ? 'nav' : link.closest('footer') ? 'footer' : page);

    if (/github\.com\/Loafer19\/vivi\/releases\/(download|latest)/.test(href)) {
      const asset = assetOf(href);
      const known = asset !== 'releases-page';
      track('download', { os: known ? assetOs(asset) : os, arch: known ? assetArch(asset) : arch, asset, source });
      return;
    }
    let url;
    try { url = new URL(href); } catch { return; }
    if (url.hostname === 'plugins.viviplayer.app') {
      track('outbound', { to: 'plugins', url: url.pathname, source });
    } else if (url.hostname === 'github.com') {
      track('outbound', { to: 'github', url: url.pathname, source });
    }
  }, true);

  // Phones and tablets: Vivi is a desktop app, so the hero offers to copy the link instead.
  const mobile = /Android|iPhone|iPad|iPod/i.test(ua)
    || Boolean(navigator.userAgentData && navigator.userAgentData.mobile === true && !/Windows/.test(ua))
    || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
  const desktopCta = document.getElementById('dl-desktop');
  const mobileNote = document.getElementById('dl-mobile');
  if (mobile && desktopCta && mobileNote) {
    desktopCta.hidden = true;
    mobileNote.hidden = false;
    const alt = document.getElementById('dl-alt');
    if (alt) alt.hidden = true;
    const button = document.getElementById('copy-site-link');
    if (button) {
      button.addEventListener('click', () => {
        const text = 'https://viviplayer.app/';
        const label = button.querySelector('span');
        const done = () => { label.textContent = 'Link copied'; setTimeout(() => { label.textContent = 'Copy link for your computer'; }, 1800); };
        (navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject()).then(done, () => {
          const area = document.createElement('textarea');
          area.value = text;
          document.body.appendChild(area);
          area.select();
          document.execCommand('copy');
          area.remove();
          done();
        });
        track('link-copy', { source: 'mobile-note' });
      });
    }
  }
})();

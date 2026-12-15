## Install {#install}

Open the [DesignWiz gallery](https://batchrouter.github.io/DesignWiz/) on any supported browser. For local use, download the offline gallery ZIP and compare its SHA-256 with the manifest, then extract it and open its `index.html`.

{{packages}}

## Quick start {#quick-start}

Choose from 17 product palettes, try the form controls and search for a preference in **Settings**. With focus inside Settings, press **Ctrl+F** or **Cmd+F** to focus settings search. Use the arrow keys to navigate matches or Escape to clear the filter. The gallery applies palette changes to its own preview and shares neither preference files nor settings with desktop apps.

## Recipes {#recipes}

### Use the DesignWiz stylesheet {#stylesheet}

In an existing Node.js project, install the published package and import its CSS through your bundler.

```sh
npm install https://github.com/BatchRouter/DesignWiz/releases/download/v0.3.1/batchrouter-designwiz-0.3.1.tgz
```

```js
import '@batchrouter/designwiz/designwiz.css';
```

Give the component container the `wiz-chrome` class and set `data-wiz-product` to a product key such as `spacewiz`. Use a native input with its label or a regular button for accessible controls.

```html
<section class="wiz-chrome" data-wiz-product="spacewiz">
  <button class="wiz-button wiz-button--primary">Apply</button>
</section>
```

### Open the source gallery locally {#local-gallery}

Use Git to clone the gallery, then open its `index.html` from disk. Node.js 20 or newer runs the local test suite.

```sh
git clone https://github.com/BatchRouter/DesignWiz.git
cd DesignWiz
npm test
```

## Reference {#reference}

- The gallery shows product colors, typography, spacing, native form controls, settings, and [product marks at common sizes](https://batchrouter.github.io/DesignWiz/#marks).
- [CSS usage and class reference](https://github.com/BatchRouter/DesignWiz#use-the-stylesheet) · [Canonical icon sources](https://github.com/BatchRouter/DesignWiz/tree/main/marks)
- The native apps use the shared Rust controls in [CoreWiz](../corewiz/#install).

## Troubleshooting {#troubleshooting}

- **The CSS has no effect.** Confirm your bundler imported the stylesheet and your controls sit inside a container with the `wiz-chrome` class.
- **The palette looks different from the desktop app.** Check the gallery’s selected product color and the active [ShellWiz theme](../shellwiz/#theme).

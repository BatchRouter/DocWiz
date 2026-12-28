## Install {#install}

Open the [DesignWiz gallery](https://batchrouter.github.io/DesignWiz/) in your browser. To use the gallery offline, download the gallery ZIP, compare its SHA-256 with the manifest, then extract it and open its `index.html`.

{{packages}}

Open the `.ewz` package with [ExeWiz](../exewiz/#install) or extract the gallery ZIP to a local folder.

## Quick start {#quick-start}

Open [Product icons](https://batchrouter.github.io/DesignWiz/#marks) to preview the marks at 16, 32 or 48 pixels and download their SVGs. Open [Wiz Sunset](https://batchrouter.github.io/DesignWiz/#wiz-sunset) to search the collection of app and system icons, including 28 suite and product marks. Search for TaskWiz or for the name of a native app.

Choose a product palette, try the form controls and search for a preference in **Settings**. With focus inside Settings, press **Ctrl+F** or **Cmd+F** to focus settings search. Use the arrow keys to navigate matches or Escape to clear the filter. The gallery applies palette changes to its own preview.

## Recipes {#recipes}

### Check a product mark at its display size {#mark-sizing}

In the gallery's product icons view, choose **48 px** and look at the same mark at **16 px**. Save the original SVG and use the `width` and `height` attributes to select the display size. The vector keeps its original colors and remains sharp at browser zoom levels and on high-density screens.

```html
<a href="docs/">
  <img src="docwiz.svg" width="48" height="48" alt="">
  DocWiz
</a>
```

For a site favicon, use the same SVG with `rel="icon"`. When you publish a changed asset at an existing URL, update the URL's version so browsers request the new file.

### Use the DesignWiz stylesheet {#stylesheet}

In an existing Node.js project, install the published package and import its CSS through your bundler.

```sh
npm install https://github.com/BatchRouter/DesignWiz/releases/download/v0.9.0/batchrouter-designwiz-0.9.0.tgz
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

### Use Wiz Sunset icons {#wiz-sunset}

Download an SVG from the gallery or import it from the npm package installed above.

```js
import spaceWizIcon from '@batchrouter/designwiz/icons/svg/spacewiz.svg';
```

Give a standalone icon an accessible name. Use empty alternative text when the adjacent product name already identifies it.

For Windows shortcuts, download the Wiz Sunset icon pack, compare its SHA-256 with the release manifest and extract it to a permanent folder. Each ICO includes ten sizes from 16 to 256 pixels. Choose the extracted ICO from the shortcut’s **Properties → Change Icon** dialog.

For Rust apps, see the [`wiz-icons` crate and identity catalog](https://github.com/BatchRouter/DesignWiz/tree/main/icons). The [product mark guide](https://github.com/BatchRouter/DesignWiz/tree/main/marks) explains how to export the artwork for desktop packages.

### Follow the shared settings style {#settings-borders}

DesignWiz 0.9.0 draws borders around settings groups by default. Change [Show settings borders in ShellWiz](../shellwiz/#settings-borders) to compare the two layouts in compatible apps. A theme change leaves each product’s mark in its original colors.

For a Rust app, use `wiz_ui::configure_product` at startup so the shared controls can follow the user’s preferences. Check keyboard focus, selected items and contrast with the borders both on and off. Changes in the web gallery affect only the preview in that tab.

### Open the source gallery locally {#local-gallery}

Use Git to clone the gallery, then open its `index.html` from disk. Node.js 20 or newer runs the local test suite.

```sh
git clone https://github.com/BatchRouter/DesignWiz.git
cd DesignWiz
npm test
```

## Reference {#reference}

- [CSS usage and class reference](https://github.com/BatchRouter/DesignWiz#use-the-stylesheet) · [Wiz product artwork source](https://github.com/BatchRouter/DesignWiz/blob/main/icons/products.mjs)
- Native apps use the [DesignWiz Rust controls](https://github.com/BatchRouter/DesignWiz/tree/v0.9.0/crates/wiz-ui). See the [CoreWiz workspace guide](../corewiz/#shared-crates) for Cargo dependencies.

## Troubleshooting {#troubleshooting}

- **The CSS has no effect.** Confirm your bundler imported the stylesheet and your controls sit inside a container with the `wiz-chrome` class.
- **The palette looks different from the desktop app.** Check the gallery’s selected product color and the active [ShellWiz theme](../shellwiz/#theme).

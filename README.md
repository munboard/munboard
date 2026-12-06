# Munboard

Munboard is a spaceflight-focused image board built on the [Oxibooru engine](https://github.com/liamw1/oxibooru), a Rust rewrite inspired by [Szurubooru](https://github.com/rr-/szurubooru). Munboard adds features for spaceflight and rocket-launch media 🚀.

If you're interested in contributing, see the [development guide](docs/DEV.md).

## Features

- Post content: images (JPG, PNG, BMP, GIF, WEBP), videos (MP4, MOV, WEBM) and documents (PDF)
- Post comments
- Post descriptions
- Post notes / annotations, including arbitrary polygons
- Rich JSON REST API ([see documentation](docs/API.md))
- Token based authentication for clients
- Rich search system
- Rich privilege system
- Autocomplete in search and while editing tags
- Tag categories
- Tag suggestions
- Tag implications (adding a tag automatically adds another)
- Tag aliases
- Pools and pool categories
- Duplicate and similarity detection
- Post rating and favoriting; comment rating
- Polished UI
- Browser configurable endless paging
- Browser configurable backdrop grid for transparent images

## Installation

It is recommended that you use Docker for deployment. See [installation instructions.](docs/INSTALL.md)

## License

[GPLv3](LICENSE.md).

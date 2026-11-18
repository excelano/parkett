# Packaging

How Parkett is built into what each platform installs. Releases are the apps in
`excelano/shipping`, run from the repository root with `ship.toml`; this
directory is what they build from.

| Path | What it is |
|---|---|
| `version.sh` | The version in the spellings the platforms want; the only reader of `Cargo.toml`'s |
| `icons/` | The icon square, for the Microsoft Store, and rounded, for the Linux desktop, with PNG exports for submission forms |
| `linux/` | The desktop entry, the rounded icon, the Parquet document icon and media type, the per-user install, and `check-libraries.sh` |
| `debian/` | `build-deb.sh`, the control file, the changelog, the copyright file and the manual page |
| `windows/` | The MSIX and its checks; its README says more |
| `demo/` | The file the store screenshots show, written by `examples/demo.rs` |
| `store-listing.toml`, `release-notes.toml` | What the Microsoft Store shows, and what a release tells it changed |
| `submission-notes.md` | What a submission form asks that no file answers |
| `privacy-entry.html` | The section for the privacy page at excelano.com/legal |

## The icon

`icons/parkett-square.svg` is a basketweave parquet floor, edge to edge, and is
what the Microsoft Store and Windows take: each applies its own shape. `icons/parkett-rounded.svg` is the same drawing clipped to a rounded
square, which `linux/icons/parkett.svg` copies, since the Linux desktop draws an
icon as it is given. `linux/icons/application-vnd.apache.parquet.svg` is the
document icon every platform gives a `.parquet` file. `windows/make-ico`
renders the Windows sizes and the PNG exports.

## The media type

Parquet's media type is `application/vnd.apache.parquet`. Neither
shared-mime-info nor Windows declares it, so each package does: a
shared-mime-info entry in the `.deb`, and a file-type association in the MSIX.

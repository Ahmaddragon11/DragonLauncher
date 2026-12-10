%undefine _hardened_build
%global debug_package %{nil}

Name:           dragon-launcher
Version:        0.5.2
Release:        1%{?dist}
Summary:        Simple Minecraft Launcher written in Rust

License:        GPLv3
URL:            https://github.com/Mrmayman/quantumlauncher
Source:         {{{ git_dir_pack }}}

BuildRequires:  rust cargo

%global _description %{expand:
A simple Minecraft Launcher written in Rust.}

%description %{_description}

%prep
{{{ git_dir_setup_macro }}}
cargo fetch

%build
cargo build --profile release

%install
install -Dm755 target/release/dragon_launcher %{buildroot}%{_bindir}/dragon-launcher
install -Dm644 assets/freedesktop/dragon-launcher.desktop %{buildroot}%{_datadir}/applications/io.github.AHMADDRAGON.DragonLauncher.desktop
install -Dm644 assets/icon/256x256/dragon_logo.png %{buildroot}%{_datadir}/pixmaps/io.github.AHMADDRAGON.DragonLauncher.png
install -Dm644 assets/icon/256x256/dragon_logo.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/io.github.AHMADDRAGON.DragonLauncher.png
install -Dm644 assets/freedesktop/dragon-launcher.metainfo.xml %{buildroot}%{_datadir}/metainfo/io.github.AHMADDRAGON.DragonLauncher.metainfo.xml

%files
%license LICENSE
%doc README.md
%{_bindir}/dragon-launcher
%{_datadir}/applications/io.github.AHMADDRAGON.DragonLauncher.desktop
%{_datadir}/pixmaps/io.github.AHMADDRAGON.DragonLauncher.png
%{_datadir}/icons/hicolor/256x256/apps/io.github.AHMADDRAGON.DragonLauncher.png
%{_datadir}/metainfo/io.github.AHMADDRAGON.DragonLauncher.metainfo.xml

%changelog
%autochangelog

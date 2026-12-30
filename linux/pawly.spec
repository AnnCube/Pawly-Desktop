Name: pawly
Version: %{pawly_version}
Release: 1%{?dist}
Summary: A 3D desktop cat for GNOME Shell 50
License: LicenseRef-Pawly
URL: https://github.com/AnnCube/Pawly-Desktop
Requires: gnome-shell >= 50
Requires: gnome-shell < 51
Requires: libayatana-appindicator-gtk3
Requires: libxkbcommon
Requires: mesa-libEGL
Requires: vulkan-loader
Requires: libwayland-client
Recommends: pipewire-alsa
Recommends: google-noto-sans-cjk-fonts
Recommends: gnome-extensions-app
Recommends: mesa-vulkan-drivers
%global debug_package %{nil}
%global uuid pawly@anncube.github.io

%description
Pawly uses a Rust renderer and a GNOME Shell extension to display a cat
on Wayland. Enable Pawly in Extensions after logging out and back in.

%install
install -Dm755 %{_sourcedir}/pawly %{buildroot}%{_bindir}/pawly
install -Dm644 %{_sourcedir}/pawly.desktop %{buildroot}%{_datadir}/applications/pawly.desktop
install -Dm644 %{_sourcedir}/pawly.png %{buildroot}%{_datadir}/icons/hicolor/128x128/apps/pawly.png
install -d %{buildroot}%{_datadir}/gnome-shell/extensions/%{uuid}
install -m644 %{_sourcedir}/{metadata.json,extension.js,pawly.png} %{buildroot}%{_datadir}/gnome-shell/extensions/%{uuid}/

%files
%{_bindir}/pawly
%{_datadir}/applications/pawly.desktop
%{_datadir}/icons/hicolor/128x128/apps/pawly.png
%{_datadir}/gnome-shell/extensions/%{uuid}/

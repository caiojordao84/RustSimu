%global debug_package %{nil}
%define _build_id_links none
%define _binary_payload w2.xzdio

Name:           rustsimu
Version:        %{pkg_version}
Release:        %{pkg_release}
Summary:        Editor CAD Eletrotecnico e Simulador de Comandos Eletricos
License:        GPL-3.0-or-later
URL:            https://github.com/caiojordao84/RustSimu
BuildArch:      x86_64
AutoReqProv:    no

Requires:       libc.so.6()(64bit)
Requires:       libfontconfig.so.1()(64bit)
Requires:       libxkbcommon.so.0()(64bit)

%description
RustSimu e escrito em Rust, com interface em Slint, inspirado no CADe_SIMU,
com editor esquematico multipagina, simulacao em tempo real para comandos
eletricos, potencia trifasica e pneumatica, alem de exportacao em PDF, SVG e CAD.

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a "%{stage_dir}/." "%{buildroot}/"

%post
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || :
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || :
fi

%postun
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || :
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || :
fi

%files
%attr(0755,root,root) /usr/bin/rustsimu
/usr/share/rustsimu
/usr/share/applications/rustsimu.desktop
/usr/share/icons/hicolor/scalable/apps/rustsimu.svg
/usr/share/icons/hicolor/256x256/apps/rustsimu.png
/usr/share/metainfo/io.github.caiojordao84.RustSimu.metainfo.xml
%dir /usr/share/doc/rustsimu
%doc /usr/share/doc/rustsimu/README.md
%license /usr/share/licenses/rustsimu/LICENSE

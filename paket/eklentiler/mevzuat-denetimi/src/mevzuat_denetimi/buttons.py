"""One command for each thing that is audited on its own: a button of the ribbon. Written by
scripts/mevzuat/denetim_eklentisi.py from stages.py; never edited by hand."""

from __future__ import annotations

from kentos import ext

from .commands import pressed


@ext.command("denetle-tam")
def denetle_tam(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "tam")


@ext.command("denetle-imar")
def denetle_imar(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "imar")


@ext.command("denetle-konu-bahce")
def denetle_konu_bahce(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:bahçe")


@ext.command("denetle-konu-imar")
def denetle_konu_imar(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:imar")


@ext.command("denetle-kutle")
def denetle_kutle(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "kutle")


@ext.command("denetle-konu-kat-yuksekligi")
def denetle_konu_kat_yuksekligi(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:kat yüksekliği")


@ext.command("denetle-konu-cikma")
def denetle_konu_cikma(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:çıkma")


@ext.command("denetle-konu-cati")
def denetle_konu_cati(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:çatı")


@ext.command("denetle-ortak")
def denetle_ortak(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "ortak")


@ext.command("denetle-konu-giris")
def denetle_konu_giris(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:giriş")


@ext.command("denetle-konu-merdiven")
def denetle_konu_merdiven(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:merdiven")


@ext.command("denetle-konu-asansor")
def denetle_konu_asansor(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:asansör")


@ext.command("denetle-konu-isiklik")
def denetle_konu_isiklik(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:ışıklık")


@ext.command("denetle-daire")
def denetle_daire(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "daire")


@ext.command("denetle-konu-mahal")
def denetle_konu_mahal(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:mahal")


@ext.command("denetle-konu-kapi")
def denetle_konu_kapi(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:kapı")


@ext.command("denetle-yangin")
def denetle_yangin(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "yangin")


@ext.command("denetle-konu-kacis")
def denetle_konu_kacis(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:kaçış")


@ext.command("denetle-konu-yangin")
def denetle_konu_yangin(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:yangın")


@ext.command("denetle-erisim")
def denetle_erisim(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "erisim")


@ext.command("denetle-otopark")
def denetle_otopark(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "otopark")


@ext.command("denetle-konu-siginak")
def denetle_konu_siginak(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:sığınak")


@ext.command("denetle-konu-otopark")
def denetle_konu_otopark(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:otopark")


@ext.command("denetle-dijital")
def denetle_dijital(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "dijital")


@ext.command("denetle-konu-katman")
def denetle_konu_katman(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:katman")


@ext.command("denetle-konu-pafta")
def denetle_konu_pafta(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:pafta")


@ext.command("denetle-konu-dosya")
def denetle_konu_dosya(ctx: ext.CommandContext) -> ext.CommandResult:
    return pressed(ctx, "konu:dosya")

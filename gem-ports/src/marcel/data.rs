//! Static MIME tables generated from the upstream Marcel gem (MIT/Apache-2.0).
//! Do not edit by hand.

#[derive(Clone, Copy)]
pub enum Offset {
    At(i32),
    Range(i32, i32),
}
pub enum Pattern {
    Bytes(&'static [u8]),
    Html,
    Xhtml,
    Bzip2,
    Hprof,
    HprofText,
    Never,
}
pub struct Rule {
    pub offset: Offset,
    pub pattern: Pattern,
    pub children: &'static [Rule],
}
pub struct MagicEntry {
    pub type_name: &'static str,
    pub rules: &'static [Rule],
}

#[rustfmt::skip]
pub static EXTENSIONS: &[(&str, &str)] = &[
    ("123", "application/vnd.lotus-1-2-3"),
    ("3dml", "text/vnd.in3d.3dml"),
    ("3ds", "image/x-3ds"),
    ("3fr", "image/x-raw-hasselblad"),
    ("3g2", "video/3gpp2"),
    ("3gp", "video/3gpp"),
    ("3mf", "application/vnd.ms-package.3dmanufacturing-3dmodel+xml"),
    ("4th", "text/x-forth"),
    ("7z", "application/x-7z-compressed"),
    ("a", "application/x-archive"),
    ("aab", "application/x-authorware-bin"),
    ("aac", "audio/aac"),
    ("aam", "application/x-authorware-map"),
    ("aart", "text/plain"),
    ("aas", "application/x-authorware-seg"),
    ("abw", "application/x-abiword"),
    ("ac", "text/plain"),
    ("ac3", "audio/ac3"),
    ("acc", "application/vnd.americandynamics.acc"),
    ("accdb", "application/vnd.ms-access"),
    ("accde", "application/vnd.ms-access"),
    ("ace", "application/x-ace-compressed"),
    ("acfm", "application/x-font-adobe-metric"),
    ("acu", "application/vnd.acucobol"),
    ("acutc", "application/vnd.acucorp"),
    ("ad", "text/x-asciidoc"),
    ("ad.txt", "text/x-asciidoc"),
    ("ada", "text/x-ada"),
    ("adb", "text/x-ada"),
    ("adf", "application/x-amiga-disk-format"),
    ("adoc", "text/x-asciidoc"),
    ("adoc.txt", "text/x-asciidoc"),
    ("adp", "audio/adpcm"),
    ("ads", "text/x-ada"),
    ("aep", "application/vnd.adobe.aftereffects.project"),
    ("aet", "application/vnd.adobe.aftereffects.template"),
    ("afm", "application/x-font-adobe-metric"),
    ("afp", "application/vnd.ibm.modcap"),
    ("ai", "application/illustrator"),
    ("aif", "audio/x-aiff"),
    ("aifc", "audio/x-aiff"),
    ("aiff", "audio/x-aiff"),
    ("air", "application/vnd.adobe.air-application-installer-package+zip"),
    ("aj", "text/x-aspectj"),
    ("al", "text/x-perl"),
    ("am", "text/plain"),
    ("amf", "application/x-amf"),
    ("amfm", "application/x-font-adobe-metric"),
    ("ami", "application/vnd.amiga.ami"),
    ("amr", "audio/amr"),
    ("anpa", "text/vnd.iptc.anpa"),
    ("apk", "application/vnd.android.package-archive"),
    ("applescript", "text/x-applescript"),
    ("application", "application/x-ms-application"),
    ("apr", "application/vnd.lotus-approach"),
    ("apt", "text/plain"),
    ("ar", "application/x-archive"),
    ("arc", "application/x-internet-archive"),
    ("arj", "application/x-arj"),
    ("arw", "image/x-raw-sony"),
    ("as", "text/x-actionscript"),
    ("asc", "text/plain"),
    ("asciidoc", "text/x-asciidoc"),
    ("asf", "video/x-ms-asf"),
    ("asice", "application/vnd.etsi.asic-e+zip"),
    ("asics", "application/vnd.etsi.asic-s+zip"),
    ("asm", "text/x-assembly"),
    ("asnd", "audio/vnd.adobe.soundbooth"),
    ("aso", "application/vnd.accpac.simply.aso"),
    ("asp", "text/asp"),
    ("aspx", "text/aspdotnet"),
    ("asx", "application/x-ms-asx"),
    ("atc", "application/vnd.acucorp"),
    ("atom", "application/atom+xml"),
    ("atomcat", "application/atomcat+xml"),
    ("atomsvc", "application/atomsvc+xml"),
    ("atx", "application/vnd.antix.game-component"),
    ("au", "audio/basic"),
    ("avi", "video/x-msvideo"),
    ("avif", "image/avif"),
    ("aw", "application/applixware"),
    ("awk", "text/x-awk"),
    ("axx", "application/x-axcrypt"),
    ("azf", "application/vnd.airzip.filesecure.azf"),
    ("azs", "application/vnd.airzip.filesecure.azs"),
    ("azw", "application/vnd.amazon.ebook"),
    ("bas", "text/x-basic"),
    ("bash", "application/x-sh"),
    ("bat", "application/x-bat"),
    ("bau", "application/vnd.openofficeorg.autotext"),
    ("bay", "image/x-raw-casio"),
    ("bcpio", "application/x-bcpio"),
    ("bdf", "application/x-font-bdf"),
    ("bdm", "application/vnd.syncml.dm+wbxml"),
    ("bh2", "application/vnd.fujitsu.oasysprs"),
    ("bib", "application/x-bibtex-text-file"),
    ("bibtex", "application/x-bibtex-text-file"),
    ("bin", "application/octet-stream"),
    ("bmi", "application/vnd.bmi"),
    ("bmp", "image/bmp"),
    ("book", "application/vnd.framemaker"),
    ("box", "application/vnd.previewsystems.box"),
    ("boz", "application/x-bzip2"),
    ("bpg", "image/x-bpg"),
    ("bpk", "application/octet-stream"),
    ("bpm", "application/bizagi-modeler"),
    ("br", "application/x-brotli"),
    ("brotli", "application/x-brotli"),
    ("bsh", "text/plain"),
    ("btif", "image/prs.btif"),
    ("bup", "application/x-dvd-ifo"),
    ("bz", "application/x-bzip"),
    ("bz2", "application/x-bzip2"),
    ("c", "text/x-c++src"),
    ("c++", "text/x-c++src"),
    ("c4d", "application/vnd.clonk.c4group"),
    ("c4f", "application/vnd.clonk.c4group"),
    ("c4g", "application/vnd.clonk.c4group"),
    ("c4p", "application/vnd.clonk.c4group"),
    ("c4u", "application/vnd.clonk.c4group"),
    ("cab", "application/vnd.ms-cab-compressed"),
    ("caf", "audio/x-caf"),
    ("cap", "application/vnd.tcpdump.pcap"),
    ("car", "application/vnd.curl.car"),
    ("cat", "application/vnd.ms-pki.seccat"),
    ("cbl", "text/x-cobol"),
    ("cbor", "application/cbor"),
    ("cc", "text/x-c++src"),
    ("cct", "application/x-director"),
    ("ccxml", "application/ccxml+xml"),
    ("cda", "application/x-cdf"),
    ("cdbcmsg", "application/vnd.contact.cmsg"),
    ("cdf", "application/x-netcdf"),
    ("cdkey", "application/vnd.mediastation.cdkey"),
    ("cdr", "application/coreldraw"),
    ("cdx", "chemical/x-cdx"),
    ("cdxml", "application/vnd.chemdraw+xml"),
    ("cdy", "application/vnd.cinderella"),
    ("cel", "image/vnd.dgn"),
    ("cer", "application/pkix-cert"),
    ("cfc", "text/x-coldfusion"),
    ("cfg", "text/x-config"),
    ("cfm", "text/x-coldfusion"),
    ("cfml", "text/x-coldfusion"),
    ("cgi", "text/x-cgi"),
    ("cgm", "image/cgm"),
    ("chat", "application/x-chat"),
    ("chm", "application/vnd.ms-htmlhelp"),
    ("chrt", "application/vnd.kde.kchart"),
    ("cif", "chemical/x-cif"),
    ("cii", "application/vnd.anser-web-certificate-issue-initiation"),
    ("cil", "application/vnd.ms-artgalry"),
    ("cl", "text/x-common-lisp"),
    ("cla", "application/vnd.claymore"),
    ("class", "application/java-vm"),
    ("classpath", "text/plain"),
    ("clj", "text/x-clojure"),
    ("clkk", "application/vnd.crick.clicker.keyboard"),
    ("clkp", "application/vnd.crick.clicker.palette"),
    ("clkt", "application/vnd.crick.clicker.template"),
    ("clkw", "application/vnd.crick.clicker.wordbank"),
    ("clkx", "application/vnd.crick.clicker"),
    ("clp", "application/x-msclip"),
    ("cls", "text/x-vbasic"),
    ("cmc", "application/vnd.cosmocaller"),
    ("cmd", "application/x-bat"),
    ("cmdf", "chemical/x-cmdf"),
    ("cml", "chemical/x-cml"),
    ("cmp", "application/vnd.yellowriver-custom-menu"),
    ("cmx", "image/x-cmx"),
    ("cnd", "text/plain"),
    ("cob", "text/x-cobol"),
    ("cod", "application/vnd.rim.cod"),
    ("coffee", "text/x-coffeescript"),
    ("com", "application/x-msdownload"),
    ("conf", "text/x-config"),
    ("config", "text/x-config"),
    ("cpio", "application/x-cpio"),
    ("cpp", "text/x-c++src"),
    ("cpt", "application/mac-compactpro"),
    ("cr2", "image/x-canon-cr2"),
    ("cr3", "image/x-canon-cr3"),
    ("crd", "application/x-mscardfile"),
    ("crl", "application/pkix-crl"),
    ("crt", "application/x-x509-cert"),
    ("crw", "image/x-raw-canon"),
    ("crx", "application/x-chrome-package"),
    ("cs", "text/x-csharp"),
    ("csh", "application/x-csh"),
    ("csml", "chemical/x-csml"),
    ("csp", "application/vnd.commonspace"),
    ("css", "text/css"),
    ("cst", "application/x-director"),
    ("csv", "text/csv"),
    ("cu", "application/cu-seeme"),
    ("curl", "text/vnd.curl"),
    ("cwiki", "text/plain"),
    ("cwk", "application/x-appleworks"),
    ("cww", "application/prs.cww"),
    ("cxt", "application/x-director"),
    ("cxx", "text/x-c++src"),
    ("d", "text/x-d"),
    ("daf", "application/vnd.mobius.daf"),
    ("data", "text/plain"),
    ("dataless", "application/vnd.fdsn.seed"),
    ("davmount", "application/davmount+xml"),
    ("dbase", "application/x-dbf"),
    ("dbase3", "application/x-dbf"),
    ("dbf", "application/x-dbf"),
    ("dcl", "text/plain"),
    ("dcr", "application/x-director"),
    ("dcs", "image/x-raw-kodak"),
    ("dcurl", "text/vnd.curl.dcurl"),
    ("dcx", "image/vnd.zbrush.dcx"),
    ("dd2", "application/vnd.oma.dd2+xml"),
    ("ddd", "application/vnd.fujixerox.ddd"),
    ("deb", "application/vnd.debian.binary-package"),
    ("def", "text/plain"),
    ("deploy", "application/octet-stream"),
    ("der", "application/x-x509-cert;format=der"),
    ("dex", "application/x-dex"),
    ("dfac", "application/vnd.dreamfactory"),
    ("dgn", "image/vnd.dgn"),
    ("dgnlib", "image/vnd.dgn"),
    ("dib", "image/bmp"),
    ("dif", "application/dif+xml"),
    ("diff", "text/x-diff"),
    ("dir", "application/x-director"),
    ("dis", "application/vnd.mobius.dis"),
    ("dist", "application/octet-stream"),
    ("distz", "application/octet-stream"),
    ("dita", "application/dita+xml;format=topic"),
    ("ditamap", "application/dita+xml;format=map"),
    ("ditaval", "application/dita+xml;format=val"),
    ("djv", "image/vnd.djvu"),
    ("djvu", "image/vnd.djvu"),
    ("dll", "application/x-msdownload"),
    ("dmg", "application/x-apple-diskimage"),
    ("dmp", "application/vnd.tcpdump.pcap"),
    ("dms", "application/octet-stream"),
    ("dna", "application/vnd.dna"),
    ("dng", "image/x-raw-adobe"),
    ("do", "application/x-stata-do"),
    ("doc", "application/msword"),
    ("docm", "application/vnd.ms-word.document.macroenabled.12"),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ("dot", "application/msword"),
    ("dotm", "application/vnd.ms-word.template.macroenabled.12"),
    ("dotx", "application/vnd.openxmlformats-officedocument.wordprocessingml.template"),
    ("dp", "application/vnd.osgi.dp"),
    ("dpg", "application/vnd.dpgraph"),
    ("dpr", "text/x-pascal"),
    ("dpx", "image/x-dpx"),
    ("drc", "video/x-dirac"),
    ("drf", "image/x-raw-kodak"),
    ("dsc", "text/prs.lines.tag"),
    ("dsp", "text/plain"),
    ("dsw", "text/plain"),
    ("dta", "application/x-stata-dta"),
    ("dtb", "application/x-dtbook+xml"),
    ("dtd", "application/xml-dtd"),
    ("dts", "audio/vnd.dts"),
    ("dtshd", "audio/vnd.dts.hd"),
    ("dump", "application/octet-stream"),
    ("dvi", "application/x-dvi"),
    ("dwf", "model/vnd.dwf"),
    ("dwfx", "model/vnd.dwfx+xps"),
    ("dwg", "image/vnd.dwg"),
    ("dxb", "image/vnd.dxb"),
    ("dxf", "image/vnd.dxf"),
    ("dxp", "application/vnd.spotfire.dxp"),
    ("dxr", "application/x-director"),
    ("e", "text/x-eiffel"),
    ("e57", "model/e57"),
    ("ear", "application/x-tika-java-enterprise-archive"),
    ("ecelp4800", "audio/vnd.nuera.ecelp4800"),
    ("ecelp7470", "audio/vnd.nuera.ecelp7470"),
    ("ecelp9600", "audio/vnd.nuera.ecelp9600"),
    ("ecma", "application/ecmascript"),
    ("edm", "application/vnd.novadigm.edm"),
    ("edx", "application/vnd.novadigm.edx"),
    ("efif", "application/vnd.picsel"),
    ("egrm", "text/plain"),
    ("ei6", "application/vnd.pg.osasli"),
    ("el", "text/x-emacs-lisp"),
    ("elc", "application/octet-stream"),
    ("emf", "image/emf"),
    ("eml", "message/rfc822"),
    ("emlx", "message/x-emlx"),
    ("emma", "application/emma+xml"),
    ("emz", "image/x-emf-compressed"),
    ("enr", "application/x-endnote-refer"),
    ("ens", "application/x-endnote-style"),
    ("ent", "text/plain"),
    ("enw", "application/x-endnote-refer"),
    ("eol", "audio/vnd.digital-winds"),
    ("eot", "application/vnd.ms-fontobject"),
    ("eps", "application/postscript"),
    ("epsf", "application/postscript"),
    ("epsi", "application/postscript"),
    ("epub", "application/epub+zip"),
    ("erf", "image/x-raw-epson"),
    ("erl", "text/x-erlang"),
    ("es3", "application/vnd.eszigno3+xml"),
    ("esf", "application/vnd.epson.esf"),
    ("et3", "application/vnd.eszigno3+xml"),
    ("etx", "text/x-setext"),
    ("exe", "application/x-dosexec"),
    ("exp", "text/x-expect"),
    ("exr", "image/aces"),
    ("ext", "application/vnd.novadigm.ext"),
    ("ez", "application/andrew-inset"),
    ("ez2", "application/vnd.ezpix-album"),
    ("ez3", "application/vnd.ezpix-package"),
    ("f", "text/x-fortran"),
    ("f4v", "video/x-f4v"),
    ("f77", "text/x-fortran"),
    ("f90", "text/x-fortran"),
    ("fb2", "application/x-fictionbook+xml"),
    ("fbs", "image/vnd.fastbidsheet"),
    ("fcs", "application/vnd.isac.fcs"),
    ("fdf", "application/vnd.fdf"),
    ("fe_launch", "application/vnd.denovo.fcselayout-link"),
    ("fff", "image/x-raw-imacon"),
    ("fg5", "application/vnd.fujitsu.oasysgp"),
    ("fgd", "application/x-director"),
    ("fh", "image/x-freehand"),
    ("fh10", "image/x-freehand"),
    ("fh11", "image/x-freehand"),
    ("fh12", "image/x-freehand"),
    ("fh4", "image/x-freehand"),
    ("fh40", "image/x-freehand"),
    ("fh5", "image/x-freehand"),
    ("fh50", "image/x-freehand"),
    ("fh7", "image/x-freehand"),
    ("fh8", "image/x-freehand"),
    ("fh9", "image/x-freehand"),
    ("fhc", "image/x-freehand"),
    ("fig", "application/x-xfig"),
    ("fit", "application/fits"),
    ("fits", "application/fits"),
    ("flac", "audio/flac"),
    ("flc", "video/x-flc"),
    ("fli", "video/x-fli"),
    ("flo", "application/vnd.micrografx.flo"),
    ("flv", "video/x-flv"),
    ("flw", "application/vnd.kde.kivio"),
    ("flx", "text/vnd.fmi.flexstor"),
    ("fly", "text/vnd.fly"),
    ("fm", "application/vnd.framemaker"),
    ("fn", "text/plain"),
    ("fnc", "application/vnd.frogans.fnc"),
    ("fo", "application/xslfo+xml"),
    ("fodp", "application/vnd.oasis.opendocument.flat.presentation"),
    ("fods", "application/vnd.oasis.opendocument.flat.spreadsheet"),
    ("fodt", "application/vnd.oasis.opendocument.flat.text"),
    ("for", "text/x-fortran"),
    ("fp7", "application/x-filemaker"),
    ("fpx", "image/vnd.fpx"),
    ("frame", "application/vnd.framemaker"),
    ("frm", "text/x-vbasic"),
    ("fsc", "application/vnd.fsc.weblaunch"),
    ("fst", "image/vnd.fst"),
    ("ft", "text/plain"),
    ("ft10", "image/x-freehand"),
    ("ft11", "image/x-freehand"),
    ("ft12", "image/x-freehand"),
    ("ft7", "image/x-freehand"),
    ("ft8", "image/x-freehand"),
    ("ft9", "image/x-freehand"),
    ("ftc", "application/vnd.fluxtime.clip"),
    ("fti", "application/vnd.anser-web-funds-transfer-initiation"),
    ("fts", "application/fits"),
    ("fv", "text/plain"),
    ("fvt", "video/vnd.fvt"),
    ("fzs", "application/vnd.fuzzysheet"),
    ("g", "text/plain"),
    ("g3", "image/g3fax"),
    ("gac", "application/vnd.groove-account"),
    ("gdl", "model/vnd.gdl"),
    ("geo", "application/vnd.dynageo"),
    ("gex", "application/vnd.geometry-explorer"),
    ("ggb", "application/vnd.geogebra.file"),
    ("ggt", "application/vnd.geogebra.tool"),
    ("ghf", "application/vnd.groove-help"),
    ("gif", "image/gif"),
    ("gim", "application/vnd.groove-identity-message"),
    ("gmx", "application/vnd.gmx"),
    ("gnucash", "application/x-gnucash"),
    ("gnumeric", "application/x-gnumeric"),
    ("go", "text/x-go"),
    ("gp4", "application/x-guitar-pro"),
    ("gpg", "application/pgp-encrypted"),
    ("gph", "application/vnd.flographit"),
    ("gpkg", "application/x-geopackage"),
    ("gpx", "application/gpx+xml"),
    ("gqf", "application/vnd.grafeq"),
    ("gqs", "application/vnd.grafeq"),
    ("gram", "application/srgs"),
    ("grb", "application/x-grib"),
    ("grb1", "application/x-grib"),
    ("grb2", "application/x-grib"),
    ("gre", "application/vnd.geometry-explorer"),
    ("grm", "text/plain"),
    ("groovy", "text/x-groovy"),
    ("grv", "application/vnd.groove-injector"),
    ("grxml", "application/srgs+xml"),
    ("gsf", "application/x-font-ghostscript"),
    ("gsheet", "application/vnd.google-apps.spreadsheet"),
    ("gslib", "audio/x-psf"),
    ("gtar", "application/x-gtar"),
    ("gtm", "application/vnd.groove-tool-message"),
    ("gtw", "model/vnd.gtw"),
    ("gv", "text/vnd.graphviz"),
    ("gz", "application/gzip"),
    ("h", "text/x-c++hdr"),
    ("h++", "text/x-c++hdr"),
    ("h261", "video/h261"),
    ("h263", "video/h263"),
    ("h264", "video/h264"),
    ("h5", "application/x-hdf"),
    ("haml", "text/x-haml"),
    ("handlers", "text/plain"),
    ("hbci", "application/vnd.hbci"),
    ("hdf", "application/x-hdf"),
    ("hdr", "application/envi.hdr"),
    ("he5", "application/x-hdf"),
    ("heic", "image/heic"),
    ("heif", "image/heif"),
    ("hfa", "application/x-erdas-hfa"),
    ("hh", "text/x-c++hdr"),
    ("hlp", "application/winhlp"),
    ("hp", "text/x-c++hdr"),
    ("hpgl", "application/vnd.hp-hpgl"),
    ("hpid", "application/vnd.hp-hpid"),
    ("hpp", "text/x-c++hdr"),
    ("hprof", "application/vnd.java.hprof"),
    ("hprof.txt", "application/vnd.java.hprof.text"),
    ("hps", "application/vnd.hp-hps"),
    ("hqx", "application/mac-binhex40"),
    ("hs", "text/x-haskell"),
    ("htc", "text/plain"),
    ("htke", "application/vnd.kenameaapp"),
    ("htm", "text/html"),
    ("html", "text/html"),
    ("hvd", "application/vnd.yamaha.hv-dic"),
    ("hvp", "application/vnd.yamaha.hv-voice"),
    ("hvs", "application/vnd.yamaha.hv-script"),
    ("hwpx", "application/hwp+zip"),
    ("hx", "text/x-haxe"),
    ("hxx", "text/x-c++hdr"),
    ("i3", "text/x-modula"),
    ("ibooks", "application/x-ibooks+zip"),
    ("icb", "image/x-tga"),
    ("icc", "application/vnd.iccprofile"),
    ("ice", "x-conference/x-cooltalk"),
    ("icm", "application/vnd.iccprofile"),
    ("icns", "image/icns"),
    ("ico", "image/vnd.microsoft.icon"),
    ("ics", "text/calendar"),
    ("idl", "text/x-idl"),
    ("idml", "application/vnd.adobe.indesign-idml-package"),
    ("ief", "image/ief"),
    ("ifb", "text/calendar"),
    ("ifm", "application/vnd.shana.informed.formdata"),
    ("ifo", "application/x-dvd-ifo"),
    ("ig", "text/x-modula"),
    ("iges", "model/iges"),
    ("igl", "application/vnd.igloader"),
    ("igs", "model/iges"),
    ("igx", "application/vnd.micrografx.igx"),
    ("ihtml", "text/plain"),
    ("iif", "application/vnd.shana.informed.interchange"),
    ("iiq", "image/x-raw-phaseone"),
    ("imp", "application/vnd.accpac.simply.imp"),
    ("ims", "application/vnd.ms-ims"),
    ("in", "text/plain"),
    ("indd", "application/x-adobe-indesign"),
    ("ini", "text/x-ini"),
    ("inx", "application/x-adobe-indesign-interchange"),
    ("ipa", "application/x-itunes-ipa"),
    ("ipk", "application/vnd.shana.informed.package"),
    ("irm", "application/vnd.ibm.rights-management"),
    ("irp", "application/vnd.irepository.package+xml"),
    ("iso", "application/x-iso9660-image"),
    ("iso19139", "text/iso19139+xml"),
    ("itk", "text/x-tcl"),
    ("itp", "application/vnd.shana.informed.formtemplate"),
    ("ivp", "application/vnd.immervision-ivp"),
    ("ivu", "application/vnd.immervision-ivu"),
    ("j2c", "image/x-jp2-codestream"),
    ("jad", "text/vnd.sun.j2me.app-descriptor"),
    ("jam", "application/vnd.jam"),
    ("jar", "application/java-archive"),
    ("java", "text/x-java-source"),
    ("jb2", "image/x-jbig2"),
    ("jbig2", "image/x-jbig2"),
    ("jdf", "application/x-jeol-jdf"),
    ("jfi", "image/jpeg"),
    ("jfif", "image/jpeg"),
    ("jif", "image/jpeg"),
    ("jisp", "application/vnd.jisp"),
    ("jks", "application/x-java-keystore"),
    ("jl", "text/x-common-lisp"),
    ("jlt", "application/vnd.hp-jlyt"),
    ("jmx", "text/plain"),
    ("jng", "video/x-jng"),
    ("jnilib", "application/x-java-jnilib"),
    ("jnlp", "application/x-java-jnlp-file"),
    ("joda", "application/vnd.joost.joda-archive"),
    ("jp2", "image/jp2"),
    ("jpe", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("jpf", "image/jpx"),
    ("jpg", "image/jpeg"),
    ("jpgm", "image/jpm"),
    ("jpgv", "video/jpeg"),
    ("jpm", "image/jpm"),
    ("js", "text/javascript"),
    ("json", "application/json"),
    ("jsp", "text/x-jsp"),
    ("junit", "text/plain"),
    ("jx", "text/plain"),
    ("jxl", "image/jxl"),
    ("k25", "image/x-raw-kodak"),
    ("kar", "audio/midi"),
    ("karbon", "application/vnd.kde.karbon"),
    ("kdc", "image/x-raw-kodak"),
    ("key", "application/vnd.apple.keynote"),
    ("kfo", "application/vnd.kde.kformula"),
    ("kia", "application/vnd.kidspiration"),
    ("kil", "application/x-killustrator"),
    ("kml", "application/vnd.google-earth.kml+xml"),
    ("kmz", "application/vnd.google-earth.kmz"),
    ("kne", "application/vnd.kinar"),
    ("knp", "application/vnd.kinar"),
    ("kon", "application/vnd.kde.kontour"),
    ("kpr", "application/vnd.kde.kpresenter"),
    ("kpt", "application/vnd.kde.kpresenter"),
    ("ksp", "application/vnd.kde.kspread"),
    ("ktr", "application/vnd.kahootz"),
    ("ktz", "application/vnd.kahootz"),
    ("kwd", "application/vnd.kde.kword"),
    ("kwt", "application/vnd.kde.kword"),
    ("l", "text/x-lex"),
    ("las", "application/x-asprs"),
    ("latex", "application/x-latex"),
    ("laz", "application/x-asprs"),
    ("lbd", "application/vnd.llamagraphics.life-balance.desktop"),
    ("lbe", "application/vnd.llamagraphics.life-balance.exchange+xml"),
    ("les", "application/vnd.hhe.lesson-player"),
    ("less", "text/x-less"),
    ("lha", "application/octet-stream"),
    ("lhs", "text/x-haskell"),
    ("link66", "application/vnd.route66.link66+xml"),
    ("lisp", "text/x-common-lisp"),
    ("list", "text/plain"),
    ("list3820", "application/vnd.ibm.modcap"),
    ("listafp", "application/vnd.ibm.modcap"),
    ("log", "text/x-log"),
    ("lostxml", "application/lost+xml"),
    ("lrf", "application/octet-stream"),
    ("lrm", "application/vnd.ms-lrm"),
    ("lsp", "text/x-common-lisp"),
    ("ltf", "application/vnd.frogans.ltf"),
    ("lua", "text/x-lua"),
    ("lvp", "audio/vnd.lucent.voice"),
    ("lwp", "application/vnd.lotus-wordpro"),
    ("lyr", "application/x-esri-layer"),
    ("lz", "application/x-lzip"),
    ("lz4", "application/x-lz4"),
    ("lzh", "application/octet-stream"),
    ("lzma", "application/x-lzma"),
    ("m", "text/x-objcsrc"),
    ("m13", "application/x-msmediaview"),
    ("m14", "application/x-msmediaview"),
    ("m1v", "video/mpeg"),
    ("m2a", "audio/mpeg"),
    ("m2v", "video/mpeg"),
    ("m3", "text/x-modula"),
    ("m3a", "audio/mpeg"),
    ("m3u", "audio/x-mpegurl"),
    ("m3u8", "application/vnd.apple.mpegurl"),
    ("m4", "text/plain"),
    ("m4a", "audio/mp4"),
    ("m4b", "audio/mp4"),
    ("m4s", "video/iso.segment"),
    ("m4u", "video/vnd.mpegurl"),
    ("m4v", "video/mp4"),
    ("ma", "application/mathematica"),
    ("mag", "application/vnd.ecowin.chart"),
    ("maker", "application/vnd.framemaker"),
    ("man", "text/troff"),
    ("manifest", "text/plain"),
    ("markdown", "text/markdown"),
    ("mat", "application/x-matlab-data"),
    ("mathml", "application/mathml+xml"),
    ("mb", "application/mathematica"),
    ("mbk", "application/vnd.mobius.mbk"),
    ("mbox", "application/mbox"),
    ("mc1", "application/vnd.medcalcdata"),
    ("mcd", "application/vnd.mcd"),
    ("mcurl", "text/vnd.curl.mcurl"),
    ("md", "text/markdown"),
    ("mdb", "application/vnd.ms-access"),
    ("mde", "application/vnd.ms-access"),
    ("mdi", "image/vnd.ms-modi"),
    ("mdo", "text/plain"),
    ("mdtext", "text/markdown"),
    ("me", "text/troff"),
    ("mef", "image/x-raw-mamiya"),
    ("memgraph", "application/x-memgraph"),
    ("mesh", "model/mesh"),
    ("meta", "text/plain"),
    ("mf", "text/plain"),
    ("mfm", "application/vnd.mfmp"),
    ("mg", "text/x-modula"),
    ("mgz", "application/vnd.proteus.magazine"),
    ("mht", "multipart/related"),
    ("mhtml", "multipart/related"),
    ("mid", "audio/midi"),
    ("midi", "audio/midi"),
    ("mif", "application/vnd.mif"),
    ("mime", "message/rfc822"),
    ("minigsf", "audio/x-psf"),
    ("minipsf", "audio/x-psf"),
    ("minipsf1", "audio/x-psf"),
    ("mj2", "video/mj2"),
    ("mjp2", "video/mj2"),
    ("mjs", "text/javascript"),
    ("mka", "audio/x-matroska"),
    ("mkd", "text/markdown"),
    ("mkv", "video/x-matroska"),
    ("ml", "text/x-ml"),
    ("mli", "text/x-ocaml"),
    ("mlp", "application/vnd.dolby.mlp"),
    ("mmap", "application/vnd.mindjet.mindmanager"),
    ("mmas", "application/vnd.mindjet.mindmanager"),
    ("mmat", "application/vnd.mindjet.mindmanager"),
    ("mmd", "application/vnd.chipnuts.karaoke-mmd"),
    ("mmf", "application/vnd.smaf"),
    ("mmmp", "application/vnd.mindjet.mindmanager"),
    ("mmp", "application/vnd.mindjet.mindmanager"),
    ("mmpt", "application/vnd.mindjet.mindmanager"),
    ("mmr", "image/vnd.fujixerox.edmics-mmr"),
    ("mng", "video/x-mng"),
    ("mny", "application/x-msmoney"),
    ("mobi", "application/x-mobipocket-ebook"),
    ("mod", "audio/x-mod"),
    ("mos", "image/x-raw-leaf"),
    ("mov", "video/quicktime"),
    ("movie", "video/x-sgi-movie"),
    ("mp2", "audio/mpeg"),
    ("mp2a", "audio/mpeg"),
    ("mp3", "audio/mpeg"),
    ("mp4", "video/mp4"),
    ("mp4a", "audio/mp4"),
    ("mp4s", "application/mp4"),
    ("mp4v", "video/mp4"),
    ("mpc", "audio/mpc"),
    ("mpd", "application/dash+xml"),
    ("mpe", "video/mpeg"),
    ("mpeg", "video/mpeg"),
    ("mpg", "video/mpeg"),
    ("mpg4", "video/mp4"),
    ("mpga", "audio/mpeg"),
    ("mpkg", "application/vnd.apple.installer+xml"),
    ("mpm", "application/vnd.blueice.multipass"),
    ("mpn", "application/vnd.mophun.application"),
    ("mpp", "application/vnd.ms-project"),
    ("mpt", "application/vnd.ms-project"),
    ("mpx", "application/x-project"),
    ("mpy", "application/vnd.ibm.minipay"),
    ("mqy", "application/vnd.mobius.mqy"),
    ("mrc", "application/marc"),
    ("mrw", "image/x-raw-minolta"),
    ("ms", "text/troff"),
    ("msa", "application/vnd.msa-disk-image"),
    ("mscml", "application/mediaservercontrol+xml"),
    ("mseed", "application/vnd.fdsn.mseed"),
    ("mseq", "application/vnd.mseq"),
    ("msf", "application/vnd.epson.msf"),
    ("msg", "application/vnd.ms-outlook"),
    ("msh", "model/mesh"),
    ("msi", "application/x-ms-installer"),
    ("msl", "application/vnd.mobius.msl"),
    ("msp", "application/x-ms-installer"),
    ("mst", "application/x-ms-installer"),
    ("msty", "application/vnd.muvee.style"),
    ("mts", "model/vnd.mts"),
    ("mus", "application/vnd.musician"),
    ("musicxml", "application/vnd.recordare.musicxml+xml"),
    ("mvb", "application/x-msmediaview"),
    ("mwf", "application/vnd.mfer"),
    ("mxf", "application/mxf"),
    ("mxl", "application/vnd.recordare.musicxml"),
    ("mxml", "application/xv+xml"),
    ("mxs", "application/vnd.triscape.mxs"),
    ("mxu", "video/vnd.mpegurl"),
    ("myd", "application/x-mysql-misam-data"),
    ("myi", "application/x-mysql-misam-compressed-index"),
    ("n-gage", "application/vnd.nokia.n-gage.symbian.install"),
    ("n3", "text/plain"),
    ("nar", "application/vnd.iptc.g2.newsmessage+xml"),
    ("nb", "application/mathematica"),
    ("nc", "application/x-netcdf"),
    ("ncx", "application/x-dtbncx+xml"),
    ("nef", "image/x-raw-nikon"),
    ("nes", "application/x-nesrom"),
    ("ngdat", "application/vnd.nokia.n-gage.data"),
    ("nitf", "image/nitf"),
    ("nlu", "application/vnd.neurolanguage.nlu"),
    ("nml", "application/vnd.enliven"),
    ("nnd", "application/vnd.noblenet-directory"),
    ("nns", "application/vnd.noblenet-sealer"),
    ("nnw", "application/vnd.noblenet-web"),
    ("npx", "image/vnd.net-fpx"),
    ("nroff", "text/troff"),
    ("nrw", "image/x-raw-nikon"),
    ("nsf", "application/vnd.lotus-notes"),
    ("ntf", "image/nitf"),
    ("numbers", "application/vnd.apple.numbers"),
    ("oa2", "application/vnd.fujitsu.oasys2"),
    ("oa3", "application/vnd.fujitsu.oasys3"),
    ("oas", "application/vnd.fujitsu.oasys"),
    ("obd", "application/x-msbinder"),
    ("ocaml", "text/x-ocaml"),
    ("oda", "application/oda"),
    ("odb", "application/vnd.oasis.opendocument.base"),
    ("odc", "application/vnd.oasis.opendocument.chart"),
    ("odf", "application/vnd.oasis.opendocument.formula"),
    ("odft", "application/vnd.oasis.opendocument.formula-template"),
    ("odg", "application/vnd.oasis.opendocument.graphics"),
    ("odi", "application/vnd.oasis.opendocument.image"),
    ("odp", "application/vnd.oasis.opendocument.presentation"),
    ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
    ("odt", "application/vnd.oasis.opendocument.text"),
    ("oga", "audio/ogg"),
    ("ogg", "audio/ogg"),
    ("ogm", "video/x-ogm"),
    ("ogv", "video/ogg"),
    ("ogx", "application/ogg"),
    ("one", "application/onenote;format=one"),
    ("onepkg", "application/onenote; format=package"),
    ("onetmp", "application/onenote"),
    ("onetoc", "application/onenote;format=onetoc2"),
    ("onetoc2", "application/onenote;format=onetoc2"),
    ("opf", "application/oebps-package+xml"),
    ("oprc", "application/vnd.palm"),
    ("opus", "audio/ogg"),
    ("orf", "image/x-raw-olympus"),
    ("org", "application/vnd.lotus-organizer"),
    ("osf", "application/vnd.yamaha.openscoreformat"),
    ("osfpvg", "application/vnd.yamaha.openscoreformat.osfpvg+xml"),
    ("ost", "application/vnd.ms-outlook-pst"),
    ("otc", "application/vnd.oasis.opendocument.chart-template"),
    ("otf", "font/otf"),
    ("otg", "application/vnd.oasis.opendocument.graphics-template"),
    ("oth", "application/vnd.oasis.opendocument.text-web"),
    ("oti", "application/vnd.oasis.opendocument.image-template"),
    ("otm", "application/vnd.oasis.opendocument.text-master"),
    ("otp", "application/vnd.oasis.opendocument.presentation-template"),
    ("ots", "application/vnd.oasis.opendocument.spreadsheet-template"),
    ("ott", "application/vnd.oasis.opendocument.text-template"),
    ("owl", "application/rdf+xml"),
    ("oxps", "application/oxps"),
    ("oxt", "application/vnd.openofficeorg.extension"),
    ("p", "text/x-pascal"),
    ("p10", "application/pkcs10"),
    ("p12", "application/x-pkcs12"),
    ("p7b", "application/x-pkcs7-certificates"),
    ("p7c", "application/pkcs7-mime"),
    ("p7m", "application/pkcs7-mime"),
    ("p7r", "application/x-pkcs7-certreqresp"),
    ("p7s", "application/pkcs7-signature"),
    ("p8", "application/pkcs8"),
    ("pack", "application/x-java-pack200"),
    ("pages", "application/vnd.apple.pages"),
    ("pam", "image/x-portable-arbitrarymap"),
    ("parquet", "application/x-parquet"),
    ("pas", "text/x-pascal"),
    ("patch", "text/x-diff"),
    ("pbd", "application/vnd.powerbuilder6"),
    ("pbm", "image/x-portable-bitmap"),
    ("pcap", "application/vnd.tcpdump.pcap"),
    ("pcapng", "application/vnd.tcpdump.pcapng"),
    ("pcf", "application/x-font-pcf"),
    ("pcl", "application/vnd.hp-pcl"),
    ("pclxl", "application/vnd.hp-pclxl"),
    ("pct", "image/x-pict"),
    ("pcurl", "application/vnd.curl.pcurl"),
    ("pcx", "image/vnd.zbrush.pcx"),
    ("pdb", "chemical/x-pdb"),
    ("pdf", "application/pdf"),
    ("pef", "image/x-raw-pentax"),
    ("pem", "application/x-x509-ca-cert"),
    ("pen", "text/plain"),
    ("perl", "text/x-perl"),
    ("pfa", "application/x-font-type1"),
    ("pfb", "application/x-font-type1"),
    ("pfm", "application/x-font-printer-metric"),
    ("pfr", "application/font-tdpfr"),
    ("pfx", "application/x-pkcs12"),
    ("pgm", "image/x-portable-graymap"),
    ("pgn", "application/x-chess-pgn"),
    ("pgp", "application/pgp-encrypted"),
    ("php", "text/x-php"),
    ("php3", "text/x-php"),
    ("php4", "text/x-php"),
    ("pic", "image/x-pict"),
    ("pict", "image/x-pict"),
    ("pkg", "application/octet-stream"),
    ("pki", "application/pkixcmp"),
    ("pkipath", "application/pkix-pkipath"),
    ("pl", "text/x-perl"),
    ("plb", "application/vnd.3gpp.pic-bw-large"),
    ("plc", "application/vnd.mobius.plc"),
    ("plf", "application/vnd.pocketlearn"),
    ("pls", "application/pls+xml"),
    ("pm", "text/x-perl"),
    ("pml", "application/vnd.ctc-posml"),
    ("png", "image/png"),
    ("pnm", "image/x-portable-anymap"),
    ("pod", "text/plain"),
    ("pom", "text/plain"),
    ("portpkg", "application/vnd.macports.portpkg"),
    ("pot", "application/vnd.ms-powerpoint"),
    ("potm", "application/vnd.ms-powerpoint.template.macroenabled.12"),
    ("potx", "application/vnd.openxmlformats-officedocument.presentationml.template"),
    ("pp", "text/x-pascal"),
    ("ppa", "application/vnd.ms-powerpoint"),
    ("ppam", "application/vnd.ms-powerpoint.addin.macroenabled.12"),
    ("ppd", "application/vnd.cups-ppd"),
    ("ppj", "image/vnd.adobe.premiere"),
    ("ppm", "image/x-portable-pixmap"),
    ("pps", "application/vnd.ms-powerpoint"),
    ("ppsm", "application/vnd.ms-powerpoint.slideshow.macroenabled.12"),
    ("ppsx", "application/vnd.openxmlformats-officedocument.presentationml.slideshow"),
    ("ppt", "application/vnd.ms-powerpoint"),
    ("pptm", "application/vnd.ms-powerpoint.presentation.macroenabled.12"),
    ("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
    ("ppz", "application/vnd.ms-powerpoint"),
    ("pqa", "application/vnd.palm"),
    ("prc", "application/x-mobipocket-ebook"),
    ("pre", "application/vnd.lotus-freelance"),
    ("prf", "application/pics-rules"),
    ("pro", "text/x-prolog"),
    ("project", "text/plain"),
    ("properties", "text/x-java-properties"),
    ("prt", "application/x-prt"),
    ("ps", "application/postscript"),
    ("psb", "image/vnd.adobe.photoshop"),
    ("psd", "image/vnd.adobe.photoshop"),
    ("psf", "application/x-font-linux-psf"),
    ("psf1", "audio/x-psf"),
    ("psflib", "audio/x-psf"),
    ("pst", "application/vnd.ms-outlook-pst"),
    ("ptid", "application/vnd.pvi.ptid1"),
    ("ptx", "image/x-raw-pentax"),
    ("pub", "application/x-mspublisher"),
    ("pvb", "application/vnd.3gpp.pic-bw-var"),
    ("pwn", "application/vnd.3m.post-it-notes"),
    ("pxn", "image/x-raw-logitech"),
    ("py", "text/x-python"),
    ("pya", "audio/vnd.ms-playready.media.pya"),
    ("pyv", "video/vnd.ms-playready.media.pyv"),
    ("qam", "application/vnd.epson.quickanime"),
    ("qbo", "application/vnd.intu.qbo"),
    ("qfx", "application/vnd.intu.qfx"),
    ("qps", "application/vnd.publishare-delta-tree"),
    ("qpw", "application/x-quattro-pro"),
    ("qt", "video/quicktime"),
    ("qwd", "application/vnd.quark.quarkxpress"),
    ("qwt", "application/vnd.quark.quarkxpress"),
    ("qxb", "application/vnd.quark.quarkxpress"),
    ("qxd", "application/vnd.quark.quarkxpress"),
    ("qxl", "application/vnd.quark.quarkxpress"),
    ("qxt", "application/vnd.quark.quarkxpress"),
    ("r", "text/x-rsrc"),
    ("r3d", "image/x-raw-red"),
    ("ra", "audio/x-pn-realaudio"),
    ("raf", "image/x-raw-fuji"),
    ("ram", "audio/x-pn-realaudio"),
    ("rar", "application/x-rar-compressed"),
    ("ras", "image/x-cmu-raster"),
    ("raw", "image/x-raw-panasonic"),
    ("rb", "text/x-ruby"),
    ("rcprofile", "application/vnd.ipunplugged.rcprofile"),
    ("rdf", "application/rdf+xml"),
    ("rdz", "application/vnd.data-vision.rdz"),
    ("rep", "application/vnd.businessobjects"),
    ("res", "application/x-dtbresource+xml"),
    ("rest", "text/x-rst"),
    ("restx", "text/x-rst"),
    ("rexx", "text/x-rexx"),
    ("rgb", "image/x-rgb"),
    ("rif", "application/reginfo+xml"),
    ("rl", "application/resource-lists+xml"),
    ("rlc", "image/vnd.fujixerox.edmics-rlc"),
    ("rld", "application/resource-lists-diff+xml"),
    ("rm", "application/vnd.rn-realmedia"),
    ("rmi", "audio/midi"),
    ("rmp", "audio/x-pn-realaudio-plugin"),
    ("rms", "application/vnd.jcp.javame.midlet-rms"),
    ("rnc", "application/relax-ng-compact-syntax"),
    ("rng", "text/plain"),
    ("rnx", "text/plain"),
    ("roff", "text/troff"),
    ("roles", "text/plain"),
    ("rpm", "application/x-rpm"),
    ("rpss", "application/vnd.nokia.radio-presets"),
    ("rpst", "application/vnd.nokia.radio-preset"),
    ("rq", "application/sparql-query"),
    ("rs", "application/rls-services+xml"),
    ("rsd", "application/rsd+xml"),
    ("rss", "application/rss+xml"),
    ("rst", "text/x-rst"),
    ("rtf", "application/rtf"),
    ("rtx", "text/richtext"),
    ("rw2", "image/x-raw-panasonic"),
    ("rwz", "image/x-raw-rawzor"),
    ("s", "text/x-assembly"),
    ("s7m", "application/x-sas-dmdb"),
    ("sa7", "application/x-sas-access"),
    ("saf", "application/vnd.yamaha.smaf-audio"),
    ("sap", "audio/x-sap"),
    ("sas", "application/x-sas"),
    ("sas7bacs", "application/x-sas-access"),
    ("sas7baud", "application/x-sas-audit"),
    ("sas7bbak", "application/x-sas-backup"),
    ("sas7bcat", "application/x-sas-catalog"),
    ("sas7bdat", "application/x-sas-data"),
    ("sas7bdmd", "application/x-sas-dmdb"),
    ("sas7bfdb", "application/x-sas-fdb"),
    ("sas7bitm", "application/x-sas-itemstor"),
    ("sas7bmdb", "application/x-sas-mddb"),
    ("sas7bndx", "application/x-sas-data-index"),
    ("sas7bpgm", "application/x-sas-program-data"),
    ("sas7bput", "application/x-sas-putility"),
    ("sas7butl", "application/x-sas-utility"),
    ("sas7bvew", "application/x-sas-view"),
    ("sass", "text/x-sass"),
    ("sav", "application/x-spss-sav"),
    ("sbml", "application/sbml+xml"),
    ("sc", "application/vnd.ibm.secure-container"),
    ("sc7", "application/x-sas-catalog"),
    ("scad", "application/x-openscad"),
    ("scala", "text/x-scala"),
    ("scd", "application/x-msschedule"),
    ("schemas", "text/plain"),
    ("scm", "text/x-scheme"),
    ("scq", "application/scvp-cv-request"),
    ("scs", "application/scvp-cv-response"),
    ("scss", "text/x-scss"),
    ("scurl", "text/vnd.curl.scurl"),
    ("sd2", "application/x-sas-data-v6"),
    ("sd7", "application/x-sas-data"),
    ("sda", "application/vnd.stardivision.draw"),
    ("sdc", "application/vnd.stardivision.calc"),
    ("sdd", "application/vnd.stardivision.impress"),
    ("sdkd", "application/vnd.solent.sdkm+xml"),
    ("sdkm", "application/vnd.solent.sdkm+xml"),
    ("sdp", "application/sdp"),
    ("sdw", "application/vnd.stardivision.writer"),
    ("sed", "text/x-sed"),
    ("see", "application/vnd.seemail"),
    ("seed", "application/vnd.fdsn.seed"),
    ("sema", "application/vnd.sema"),
    ("semd", "application/vnd.semd"),
    ("semf", "application/vnd.semf"),
    ("ser", "application/java-serialized-object"),
    ("setpay", "application/set-payment-initiation"),
    ("setreg", "application/set-registration-initiation"),
    ("sf7", "application/x-sas-fdb"),
    ("sfd-hdstx", "application/vnd.hydrostatix.sof-data"),
    ("sfdu", "application/x-sfdu"),
    ("sfs", "application/vnd.spotfire.sfs"),
    ("sgl", "application/vnd.stardivision.writer-global"),
    ("sgm", "text/sgml"),
    ("sgml", "text/sgml"),
    ("sh", "application/x-sh"),
    ("shar", "application/x-shar"),
    ("shf", "application/shf+xml"),
    ("shp", "application/x-shapefile"),
    ("shw", "application/x-corelpresentations"),
    ("si7", "application/x-sas-data-index"),
    ("sib", "application/x-sibelius"),
    ("sig", "application/pgp-signature"),
    ("silo", "model/mesh"),
    ("sis", "application/vnd.symbian.install"),
    ("sisx", "application/vnd.symbian.install"),
    ("sit", "application/x-stuffit"),
    ("sitx", "application/x-stuffitx"),
    ("skd", "application/vnd.koan"),
    ("skm", "application/vnd.koan"),
    ("skp", "application/vnd.koan"),
    ("skt", "application/vnd.koan"),
    ("sldasm", "application/sldworks"),
    ("slddrw", "application/sldworks"),
    ("sldm", "application/vnd.ms-powerpoint.slide.macroenabled.12"),
    ("sldprt", "application/sldworks"),
    ("sldx", "application/vnd.openxmlformats-officedocument.presentationml.slide"),
    ("slt", "application/vnd.epson.salt"),
    ("sm7", "application/x-sas-mddb"),
    ("smf", "application/vnd.stardivision.math"),
    ("smi", "application/smil+xml"),
    ("smil", "application/smil+xml"),
    ("sml", "application/smil+xml"),
    ("snd", "audio/basic"),
    ("snf", "application/x-font-snf"),
    ("so", "application/octet-stream"),
    ("sp7", "application/x-sas-putility"),
    ("spc", "application/x-pkcs7-certificates"),
    ("spf", "application/vnd.yamaha.smaf-phrase"),
    ("spl", "application/x-futuresplash"),
    ("spot", "text/vnd.in3d.spot"),
    ("spp", "application/scvp-vp-response"),
    ("spq", "application/scvp-vp-request"),
    ("spx", "audio/speex"),
    ("sql", "application/sql"),
    ("sr2", "image/x-raw-sony"),
    ("sr7", "application/x-sas-itemstor"),
    ("src", "application/x-wais-source"),
    ("srf", "image/x-raw-sony"),
    ("srl", "application/sereal"),
    ("srt", "application/x-subrip"),
    ("srx", "application/sparql-results+xml"),
    ("ss7", "application/x-sas-program-data"),
    ("sse", "application/vnd.kodak-descriptor"),
    ("ssf", "application/vnd.epson.ssf"),
    ("ssml", "application/ssml+xml"),
    ("st", "text/x-stsrc"),
    ("st7", "application/x-sas-audit"),
    ("stc", "application/vnd.sun.xml.calc.template"),
    ("std", "application/vnd.sun.xml.draw.template"),
    ("stf", "application/vnd.wt.stf"),
    ("sti", "application/vnd.sun.xml.impress.template"),
    ("stk", "application/hyperstudio"),
    ("stl", "model/x.stl-binary"),
    ("str", "application/vnd.pg.format"),
    ("stw", "application/vnd.sun.xml.writer.template"),
    ("stx", "application/x-sas-transport"),
    ("su7", "application/x-sas-utility"),
    ("sus", "application/vnd.sus-calendar"),
    ("susp", "application/vnd.sus-calendar"),
    ("sv4cpio", "application/x-sv4cpio"),
    ("sv4crc", "application/x-sv4crc"),
    ("sv7", "application/x-sas-view"),
    ("svd", "application/vnd.svd"),
    ("svg", "image/svg+xml"),
    ("svgz", "image/svg+xml"),
    ("swa", "application/x-director"),
    ("swf", "application/vnd.adobe.flash.movie"),
    ("swi", "application/vnd.arastra.swi"),
    ("sxc", "application/vnd.sun.xml.calc"),
    ("sxd", "application/vnd.sun.xml.draw"),
    ("sxg", "application/vnd.sun.xml.writer.global"),
    ("sxi", "application/vnd.sun.xml.impress"),
    ("sxm", "application/vnd.sun.xml.math"),
    ("sxw", "application/vnd.sun.xml.writer"),
    ("sz", "application/x-snappy-framed"),
    ("t", "text/troff"),
    ("tao", "application/vnd.tao.intent-module-archive"),
    ("tar", "application/x-tar"),
    ("tbz", "application/x-bzip"),
    ("tbz2", "application/x-bzip2"),
    ("tcap", "application/vnd.3gpp2.tcap"),
    ("tcl", "text/x-tcl"),
    ("tcsh", "application/x-csh"),
    ("teacher", "application/vnd.smart.teacher"),
    ("tex", "application/x-tex"),
    ("texi", "application/x-texinfo"),
    ("texinfo", "application/x-texinfo"),
    ("text", "text/plain"),
    ("tfm", "application/x-tex-tfm"),
    ("tga", "image/x-tga"),
    ("tgz", "application/gzip"),
    ("thmx", "application/vnd.openxmlformats-officedocument.presentationml.presentation"),
    ("tif", "image/tiff"),
    ("tiff", "image/tiff"),
    ("tk", "text/x-tcl"),
    ("tld", "text/plain"),
    ("tmo", "application/vnd.tmobile-livetv"),
    ("tmx", "application/x-tmx"),
    ("toast", "application/x-roxio-toast"),
    ("torrent", "application/x-bittorrent"),
    ("tpl", "application/vnd.groove-tool-template"),
    ("tpt", "application/vnd.trid.tpt"),
    ("tr", "text/troff"),
    ("tra", "application/vnd.trueapp"),
    ("trm", "application/x-msterminal"),
    ("tsd", "application/timestamped-data"),
    ("tsv", "text/tab-separated-values"),
    ("ttc", "font/ttf"),
    ("ttf", "font/ttf"),
    ("ttml", "application/ttml+xml"),
    ("twd", "application/vnd.simtech-mindmapper"),
    ("twds", "application/vnd.simtech-mindmapper"),
    ("txd", "application/vnd.genomatix.tuxedo"),
    ("txf", "application/vnd.mobius.txf"),
    ("txt", "text/plain"),
    ("types", "text/plain"),
    ("tzx", "application/x-spectrum-tzx"),
    ("u32", "application/x-authorware-bin"),
    ("uc2", "application/x-uc2-compressed"),
    ("udeb", "application/vnd.debian.binary-package"),
    ("ufd", "application/vnd.ufdl"),
    ("ufdl", "application/vnd.ufdl"),
    ("umj", "application/vnd.umajin"),
    ("unityweb", "application/vnd.unity"),
    ("uoml", "application/vnd.uoml+xml"),
    ("uri", "text/uri-list"),
    ("uris", "text/uri-list"),
    ("urls", "text/uri-list"),
    ("ustar", "application/x-ustar"),
    ("utz", "application/vnd.uiq.theme"),
    ("uu", "text/x-uuencode"),
    ("v", "text/x-verilog"),
    ("vb", "text/x-vbdotnet"),
    ("vbs", "text/x-vbscript"),
    ("vcd", "application/x-cdlink"),
    ("vcf", "text/vcard"),
    ("vcg", "application/vnd.groove-vcard"),
    ("vcs", "text/x-vcalendar"),
    ("vcx", "application/vnd.vcx"),
    ("vda", "image/x-tga"),
    ("vf", "application/x-tex-virtual-font"),
    ("vhd", "text/x-vhdl"),
    ("vhdl", "text/x-vhdl"),
    ("vis", "application/vnd.visionary"),
    ("viv", "video/vnd.vivo"),
    ("vm", "text/plain"),
    ("vmdk", "application/x-vmdk"),
    ("vor", "application/x-staroffice-template"),
    ("vox", "application/x-authorware-bin"),
    ("vrml", "model/vrml"),
    ("vsd", "application/vnd.visio"),
    ("vsdm", "application/vnd.ms-visio.drawing.macroEnabled.12"),
    ("vsdx", "application/vnd.ms-visio.drawing"),
    ("vsf", "application/vnd.vsf"),
    ("vsl", "text/plain"),
    ("vss", "application/vnd.visio"),
    ("vssm", "application/vnd.ms-visio.stencil.macroEnabled.12"),
    ("vssx", "application/vnd.ms-visio.stencil"),
    ("vst", "application/vnd.visio"),
    ("vstm", "application/vnd.ms-visio.template.macroEnabled.12"),
    ("vstx", "application/vnd.ms-visio.template"),
    ("vsw", "application/vnd.visio"),
    ("vtt", "text/vtt"),
    ("vtu", "model/vnd.vtu"),
    ("vxml", "application/voicexml+xml"),
    ("w3d", "application/x-director"),
    ("w60", "application/vnd.wordperfect"),
    ("wad", "application/x-doom"),
    ("war", "application/x-tika-java-web-archive"),
    ("warc", "application/warc"),
    ("warc.gz", "application/warc+gz"),
    ("wasm", "application/wasm"),
    ("wav", "audio/x-wav"),
    ("wax", "audio/x-ms-wax"),
    ("wb1", "application/x-quattro-pro"),
    ("wb2", "application/x-quattro-pro"),
    ("wb3", "application/x-quattro-pro"),
    ("wbmp", "image/vnd.wap.wbmp"),
    ("wbs", "application/vnd.criticaltools.wbs+xml"),
    ("wbxml", "application/vnd.wap.wbxml"),
    ("wcm", "application/vnd.ms-works"),
    ("wdb", "application/vnd.ms-works"),
    ("webarchive", "application/x-webarchive"),
    ("webm", "video/webm"),
    ("webmanifest", "application/manifest+json"),
    ("webp", "image/webp"),
    ("wk1", "application/vnd.lotus-1-2-3"),
    ("wk2", "application/vnd.lotus-1-2-3"),
    ("wk3", "application/vnd.lotus-1-2-3"),
    ("wk4", "application/vnd.lotus-1-2-3"),
    ("wkq", "application/x-quattro-pro"),
    ("wks", "application/vnd.ms-works"),
    ("wl", "application/vnd.wolfram.wl"),
    ("wm", "video/x-ms-wm"),
    ("wma", "audio/x-ms-wma"),
    ("wmd", "application/x-ms-wmd"),
    ("wmf", "image/wmf"),
    ("wml", "text/vnd.wap.wml"),
    ("wmlc", "application/vnd.wap.wmlc"),
    ("wmls", "text/vnd.wap.wmlscript"),
    ("wmlsc", "application/vnd.wap.wmlscriptc"),
    ("wmv", "video/x-ms-wmv"),
    ("wmx", "video/x-ms-wmx"),
    ("wmz", "application/x-ms-wmz"),
    ("woff", "font/woff"),
    ("woff2", "font/woff2"),
    ("wp", "application/vnd.wordperfect"),
    ("wp5", "application/vnd.wordperfect"),
    ("wp6", "application/vnd.wordperfect"),
    ("wp61", "application/vnd.wordperfect"),
    ("wpd", "application/vnd.wordperfect"),
    ("wpl", "application/vnd.ms-wpl"),
    ("wps", "application/vnd.ms-works"),
    ("wpt", "application/vnd.wordperfect"),
    ("wq1", "application/x-quattro-pro"),
    ("wq2", "application/x-quattro-pro"),
    ("wqd", "application/vnd.wqd"),
    ("wri", "application/x-mswrite"),
    ("wrl", "model/vrml"),
    ("wsdd", "text/plain"),
    ("wsdl", "application/wsdl+xml"),
    ("wspolicy", "application/wspolicy+xml"),
    ("wtb", "application/vnd.webturbo"),
    ("wvx", "video/x-ms-wvx"),
    ("x32", "application/x-authorware-bin"),
    ("x3d", "application/vnd.hzn-3d-crossword"),
    ("x3f", "image/x-raw-sigma"),
    ("xap", "application/x-silverlight-app"),
    ("xar", "application/vnd.xara"),
    ("xargs", "text/plain"),
    ("xbap", "application/x-ms-xbap"),
    ("xbd", "application/vnd.fujixerox.docuworks.binder"),
    ("xbm", "image/x-xbitmap"),
    ("xcat", "text/plain"),
    ("xcf", "image/x-xcf"),
    ("xconf", "text/x-config"),
    ("xdm", "application/vnd.syncml.dm+xml"),
    ("xdp", "application/vnd.adobe.xdp+xml"),
    ("xdw", "application/vnd.fujixerox.docuworks"),
    ("xegrm", "text/plain"),
    ("xenc", "application/xenc+xml"),
    ("xer", "application/patch-ops-error+xml"),
    ("xfdf", "application/vnd.adobe.xfdf"),
    ("xfdl", "application/vnd.xfdl"),
    ("xgrm", "text/plain"),
    ("xht", "application/xhtml+xml"),
    ("xhtml", "application/xhtml+xml"),
    ("xhtml2", "application/xhtml+xml"),
    ("xhvml", "application/xv+xml"),
    ("xif", "image/vnd.xiff"),
    ("xla", "application/vnd.ms-excel"),
    ("xlam", "application/vnd.ms-excel.addin.macroenabled.12"),
    ("xlc", "application/vnd.ms-excel"),
    ("xld", "application/vnd.ms-excel"),
    ("xlex", "text/plain"),
    ("xlf", "application/xliff+xml"),
    ("xliff", "application/xliff+xml"),
    ("xll", "application/vnd.ms-excel"),
    ("xlm", "application/vnd.ms-excel"),
    ("xlog", "text/plain"),
    ("xlr", "application/x-tika-msworks-spreadsheet"),
    ("xls", "application/vnd.ms-excel"),
    ("xlsb", "application/vnd.ms-excel.sheet.binary.macroenabled.12"),
    ("xlsm", "application/vnd.ms-excel.sheet.macroenabled.12"),
    ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    ("xlt", "application/vnd.ms-excel"),
    ("xltm", "application/vnd.ms-excel.template.macroenabled.12"),
    ("xltx", "application/vnd.openxmlformats-officedocument.spreadsheetml.template"),
    ("xlw", "application/vnd.ms-excel"),
    ("xlz", "application/x-xliff+zip"),
    ("xmap", "text/plain"),
    ("xmind", "application/x-xmind"),
    ("xml", "application/xml"),
    ("xmp", "application/rdf+xml"),
    ("xo", "application/vnd.olpc-sugar"),
    ("xop", "application/xop+xml"),
    ("xpi", "application/x-xpinstall"),
    ("xpm", "image/x-xpixmap"),
    ("xport", "application/x-sas-xport"),
    ("xpr", "application/vnd.is-xpr"),
    ("xps", "application/vnd.ms-xpsdocument"),
    ("xpt", "application/x-sas-xport"),
    ("xpw", "application/vnd.intercon.formnet"),
    ("xpx", "application/vnd.intercon.formnet"),
    ("xq", "application/xquery"),
    ("xquery", "application/xquery"),
    ("xroles", "text/plain"),
    ("xsamples", "text/plain"),
    ("xsd", "application/xml"),
    ("xsl", "application/xml"),
    ("xslfo", "application/xslfo+xml"),
    ("xslt", "application/xslt+xml"),
    ("xsm", "application/vnd.syncml+xml"),
    ("xsp", "text/plain"),
    ("xspf", "application/xspf+xml"),
    ("xtest", "text/plain"),
    ("xul", "application/vnd.mozilla.xul+xml"),
    ("xvm", "application/xv+xml"),
    ("xvml", "application/xv+xml"),
    ("xwd", "image/x-xwindowdump"),
    ("xweb", "text/plain"),
    ("xwelcome", "text/plain"),
    ("xyz", "chemical/x-xyz"),
    ("xz", "application/x-xz"),
    ("y", "text/x-yacc"),
    ("yaml", "application/yaml"),
    ("yml", "application/yaml"),
    ("z", "application/x-compress"),
    ("zaz", "application/vnd.zzazz.deck+xml"),
    ("zip", "application/zip"),
    ("zipx", "application/zip"),
    ("zir", "application/vnd.zul"),
    ("zirz", "application/vnd.zul"),
    ("zmm", "application/vnd.handheld-entertainment+xml"),
    ("zoo", "application/x-zoo"),
    ("zst", "application/zstd"),
];

#[rustfmt::skip]
pub static TYPE_EXTS: &[(&str, &[&str])] = &[
    ("application/andrew-inset", &["ez"]),
    ("application/applixware", &["aw"]),
    ("application/atom+xml", &["atom"]),
    ("application/atomcat+xml", &["atomcat"]),
    ("application/atomsvc+xml", &["atomsvc"]),
    ("application/bizagi-modeler", &["bpm"]),
    ("application/cbor", &["cbor"]),
    ("application/ccxml+xml", &["ccxml"]),
    ("application/coreldraw", &["cdr"]),
    ("application/cu-seeme", &["cu"]),
    ("application/dash+xml", &["mpd"]),
    ("application/davmount+xml", &["davmount"]),
    ("application/dif+xml", &["dif"]),
    ("application/dita+xml;format=map", &["ditamap"]),
    ("application/dita+xml;format=topic", &["dita"]),
    ("application/dita+xml;format=val", &["ditaval"]),
    ("application/ecmascript", &["ecma"]),
    ("application/emma+xml", &["emma"]),
    ("application/envi.hdr", &["hdr"]),
    ("application/epub+zip", &["epub"]),
    ("application/fits", &["fits", "fit", "fts"]),
    ("application/font-tdpfr", &["pfr"]),
    ("application/gpx+xml", &["gpx"]),
    ("application/gzip", &["gz", "tgz"]),
    ("application/hwp+zip", &["hwpx"]),
    ("application/hyperstudio", &["stk"]),
    ("application/illustrator", &["ai"]),
    ("application/java-archive", &["jar"]),
    ("application/java-serialized-object", &["ser"]),
    ("application/java-vm", &["class"]),
    ("application/json", &["json"]),
    ("application/lost+xml", &["lostxml"]),
    ("application/mac-binhex40", &["hqx"]),
    ("application/mac-compactpro", &["cpt"]),
    ("application/manifest+json", &["webmanifest"]),
    ("application/marc", &["mrc"]),
    ("application/mathematica", &["ma", "nb", "mb"]),
    ("application/mathml+xml", &["mathml"]),
    ("application/mbox", &["mbox"]),
    ("application/mediaservercontrol+xml", &["mscml"]),
    ("application/mp4", &["mp4s"]),
    ("application/msword", &["doc", "dot"]),
    ("application/mxf", &["mxf"]),
    ("application/octet-stream", &["bin", "dms", "lha", "lrf", "lzh", "so", "dist", "distz", "pkg", "bpk", "dump", "elc", "deploy"]),
    ("application/oda", &["oda"]),
    ("application/oebps-package+xml", &["opf"]),
    ("application/ogg", &["ogx"]),
    ("application/onenote", &["onetmp"]),
    ("application/onenote; format=package", &["onepkg"]),
    ("application/onenote;format=one", &["one"]),
    ("application/onenote;format=onetoc2", &["onetoc", "onetoc2"]),
    ("application/oxps", &["oxps"]),
    ("application/patch-ops-error+xml", &["xer"]),
    ("application/pdf", &["pdf"]),
    ("application/pgp-encrypted", &["pgp", "gpg"]),
    ("application/pgp-signature", &["asc", "sig"]),
    ("application/pics-rules", &["prf"]),
    ("application/pkcs10", &["p10"]),
    ("application/pkcs7-mime", &["p7m", "p7c"]),
    ("application/pkcs7-signature", &["p7s"]),
    ("application/pkcs8", &["p8"]),
    ("application/pkix-cert", &["cer"]),
    ("application/pkix-crl", &["crl"]),
    ("application/pkix-pkipath", &["pkipath"]),
    ("application/pkixcmp", &["pki"]),
    ("application/pls+xml", &["pls"]),
    ("application/postscript", &["ps", "eps", "epsf", "epsi"]),
    ("application/prs.cww", &["cww"]),
    ("application/rdf+xml", &["rdf", "owl", "xmp"]),
    ("application/reginfo+xml", &["rif"]),
    ("application/relax-ng-compact-syntax", &["rnc"]),
    ("application/resource-lists+xml", &["rl"]),
    ("application/resource-lists-diff+xml", &["rld"]),
    ("application/rls-services+xml", &["rs"]),
    ("application/rsd+xml", &["rsd"]),
    ("application/rss+xml", &["rss"]),
    ("application/rtf", &["rtf"]),
    ("application/sbml+xml", &["sbml"]),
    ("application/scvp-cv-request", &["scq"]),
    ("application/scvp-cv-response", &["scs"]),
    ("application/scvp-vp-request", &["spq"]),
    ("application/scvp-vp-response", &["spp"]),
    ("application/sdp", &["sdp"]),
    ("application/sereal", &["srl"]),
    ("application/set-payment-initiation", &["setpay"]),
    ("application/set-registration-initiation", &["setreg"]),
    ("application/shf+xml", &["shf"]),
    ("application/sldworks", &["sldprt", "sldasm", "slddrw"]),
    ("application/smil+xml", &["smi", "smil", "sml"]),
    ("application/sparql-query", &["rq"]),
    ("application/sparql-results+xml", &["srx"]),
    ("application/sql", &["sql"]),
    ("application/srgs", &["gram"]),
    ("application/srgs+xml", &["grxml"]),
    ("application/ssml+xml", &["ssml"]),
    ("application/timestamped-data", &["tsd"]),
    ("application/ttml+xml", &["ttml"]),
    ("application/vnd.3gpp.pic-bw-large", &["plb"]),
    ("application/vnd.3gpp.pic-bw-small", &["psb"]),
    ("application/vnd.3gpp.pic-bw-var", &["pvb"]),
    ("application/vnd.3gpp2.tcap", &["tcap"]),
    ("application/vnd.3m.post-it-notes", &["pwn"]),
    ("application/vnd.accpac.simply.aso", &["aso"]),
    ("application/vnd.accpac.simply.imp", &["imp"]),
    ("application/vnd.acucobol", &["acu"]),
    ("application/vnd.acucorp", &["atc", "acutc"]),
    ("application/vnd.adobe.aftereffects.project", &["aep"]),
    ("application/vnd.adobe.aftereffects.template", &["aet"]),
    ("application/vnd.adobe.air-application-installer-package+zip", &["air"]),
    ("application/vnd.adobe.flash.movie", &["swf"]),
    ("application/vnd.adobe.indesign-idml-package", &["idml"]),
    ("application/vnd.adobe.xdp+xml", &["xdp"]),
    ("application/vnd.adobe.xfdf", &["xfdf"]),
    ("application/vnd.airzip.filesecure.azf", &["azf"]),
    ("application/vnd.airzip.filesecure.azs", &["azs"]),
    ("application/vnd.amazon.ebook", &["azw"]),
    ("application/vnd.americandynamics.acc", &["acc"]),
    ("application/vnd.amiga.ami", &["ami"]),
    ("application/vnd.android.package-archive", &["apk"]),
    ("application/vnd.anser-web-certificate-issue-initiation", &["cii"]),
    ("application/vnd.anser-web-funds-transfer-initiation", &["fti"]),
    ("application/vnd.antix.game-component", &["atx"]),
    ("application/vnd.apple.installer+xml", &["mpkg"]),
    ("application/vnd.apple.keynote", &["key"]),
    ("application/vnd.apple.mpegurl", &["m3u8"]),
    ("application/vnd.apple.numbers", &["numbers"]),
    ("application/vnd.apple.pages", &["pages"]),
    ("application/vnd.arastra.swi", &["swi"]),
    ("application/vnd.blueice.multipass", &["mpm"]),
    ("application/vnd.bmi", &["bmi"]),
    ("application/vnd.businessobjects", &["rep"]),
    ("application/vnd.chemdraw+xml", &["cdxml"]),
    ("application/vnd.chipnuts.karaoke-mmd", &["mmd"]),
    ("application/vnd.cinderella", &["cdy"]),
    ("application/vnd.claymore", &["cla"]),
    ("application/vnd.clonk.c4group", &["c4g", "c4d", "c4f", "c4p", "c4u"]),
    ("application/vnd.commonspace", &["csp"]),
    ("application/vnd.contact.cmsg", &["cdbcmsg"]),
    ("application/vnd.cosmocaller", &["cmc"]),
    ("application/vnd.crick.clicker", &["clkx"]),
    ("application/vnd.crick.clicker.keyboard", &["clkk"]),
    ("application/vnd.crick.clicker.palette", &["clkp"]),
    ("application/vnd.crick.clicker.template", &["clkt"]),
    ("application/vnd.crick.clicker.wordbank", &["clkw"]),
    ("application/vnd.criticaltools.wbs+xml", &["wbs"]),
    ("application/vnd.ctc-posml", &["pml"]),
    ("application/vnd.cups-ppd", &["ppd"]),
    ("application/vnd.curl.car", &["car"]),
    ("application/vnd.curl.pcurl", &["pcurl"]),
    ("application/vnd.data-vision.rdz", &["rdz"]),
    ("application/vnd.debian.binary-package", &["deb", "udeb"]),
    ("application/vnd.denovo.fcselayout-link", &["fe_launch"]),
    ("application/vnd.dna", &["dna"]),
    ("application/vnd.dolby.mlp", &["mlp"]),
    ("application/vnd.dpgraph", &["dpg"]),
    ("application/vnd.dreamfactory", &["dfac"]),
    ("application/vnd.dynageo", &["geo"]),
    ("application/vnd.ecowin.chart", &["mag"]),
    ("application/vnd.enliven", &["nml"]),
    ("application/vnd.epson.esf", &["esf"]),
    ("application/vnd.epson.msf", &["msf"]),
    ("application/vnd.epson.quickanime", &["qam"]),
    ("application/vnd.epson.salt", &["slt"]),
    ("application/vnd.epson.ssf", &["ssf"]),
    ("application/vnd.eszigno3+xml", &["es3", "et3"]),
    ("application/vnd.etsi.asic-e+zip", &["asice"]),
    ("application/vnd.etsi.asic-s+zip", &["asics"]),
    ("application/vnd.ezpix-album", &["ez2"]),
    ("application/vnd.ezpix-package", &["ez3"]),
    ("application/vnd.fdf", &["fdf"]),
    ("application/vnd.fdsn.mseed", &["mseed"]),
    ("application/vnd.fdsn.seed", &["seed", "dataless"]),
    ("application/vnd.flographit", &["gph"]),
    ("application/vnd.fluxtime.clip", &["ftc"]),
    ("application/vnd.framemaker", &["fm", "frame", "maker", "book"]),
    ("application/vnd.frogans.fnc", &["fnc"]),
    ("application/vnd.frogans.ltf", &["ltf"]),
    ("application/vnd.fsc.weblaunch", &["fsc"]),
    ("application/vnd.fujitsu.oasys", &["oas"]),
    ("application/vnd.fujitsu.oasys2", &["oa2"]),
    ("application/vnd.fujitsu.oasys3", &["oa3"]),
    ("application/vnd.fujitsu.oasysgp", &["fg5"]),
    ("application/vnd.fujitsu.oasysprs", &["bh2"]),
    ("application/vnd.fujixerox.ddd", &["ddd"]),
    ("application/vnd.fujixerox.docuworks", &["xdw"]),
    ("application/vnd.fujixerox.docuworks.binder", &["xbd"]),
    ("application/vnd.fuzzysheet", &["fzs"]),
    ("application/vnd.genomatix.tuxedo", &["txd"]),
    ("application/vnd.geogebra.file", &["ggb"]),
    ("application/vnd.geogebra.tool", &["ggt"]),
    ("application/vnd.geometry-explorer", &["gex", "gre"]),
    ("application/vnd.gmx", &["gmx"]),
    ("application/vnd.google-apps.spreadsheet", &["gsheet"]),
    ("application/vnd.google-earth.kml+xml", &["kml"]),
    ("application/vnd.google-earth.kmz", &["kmz"]),
    ("application/vnd.grafeq", &["gqf", "gqs"]),
    ("application/vnd.groove-account", &["gac"]),
    ("application/vnd.groove-help", &["ghf"]),
    ("application/vnd.groove-identity-message", &["gim"]),
    ("application/vnd.groove-injector", &["grv"]),
    ("application/vnd.groove-tool-message", &["gtm"]),
    ("application/vnd.groove-tool-template", &["tpl"]),
    ("application/vnd.groove-vcard", &["vcg"]),
    ("application/vnd.handheld-entertainment+xml", &["zmm"]),
    ("application/vnd.hbci", &["hbci"]),
    ("application/vnd.hhe.lesson-player", &["les"]),
    ("application/vnd.hp-hpgl", &["hpgl"]),
    ("application/vnd.hp-hpid", &["hpid"]),
    ("application/vnd.hp-hps", &["hps"]),
    ("application/vnd.hp-jlyt", &["jlt"]),
    ("application/vnd.hp-pcl", &["pcl"]),
    ("application/vnd.hp-pclxl", &["pclxl"]),
    ("application/vnd.hydrostatix.sof-data", &["sfd-hdstx"]),
    ("application/vnd.hzn-3d-crossword", &["x3d"]),
    ("application/vnd.ibm.minipay", &["mpy"]),
    ("application/vnd.ibm.modcap", &["afp", "listafp", "list3820"]),
    ("application/vnd.ibm.rights-management", &["irm"]),
    ("application/vnd.ibm.secure-container", &["sc"]),
    ("application/vnd.iccprofile", &["icc", "icm"]),
    ("application/vnd.igloader", &["igl"]),
    ("application/vnd.immervision-ivp", &["ivp"]),
    ("application/vnd.immervision-ivu", &["ivu"]),
    ("application/vnd.intercon.formnet", &["xpw", "xpx"]),
    ("application/vnd.intu.qbo", &["qbo"]),
    ("application/vnd.intu.qfx", &["qfx"]),
    ("application/vnd.iptc.g2.newsmessage+xml", &["nar"]),
    ("application/vnd.ipunplugged.rcprofile", &["rcprofile"]),
    ("application/vnd.irepository.package+xml", &["irp"]),
    ("application/vnd.is-xpr", &["xpr"]),
    ("application/vnd.isac.fcs", &["fcs"]),
    ("application/vnd.jam", &["jam"]),
    ("application/vnd.java.hprof", &["hprof"]),
    ("application/vnd.java.hprof.text", &["hprof.txt"]),
    ("application/vnd.jcp.javame.midlet-rms", &["rms"]),
    ("application/vnd.jisp", &["jisp"]),
    ("application/vnd.joost.joda-archive", &["joda"]),
    ("application/vnd.kahootz", &["ktz", "ktr"]),
    ("application/vnd.kde.karbon", &["karbon"]),
    ("application/vnd.kde.kchart", &["chrt"]),
    ("application/vnd.kde.kformula", &["kfo"]),
    ("application/vnd.kde.kivio", &["flw"]),
    ("application/vnd.kde.kontour", &["kon"]),
    ("application/vnd.kde.kpresenter", &["kpr", "kpt"]),
    ("application/vnd.kde.kspread", &["ksp"]),
    ("application/vnd.kde.kword", &["kwd", "kwt"]),
    ("application/vnd.kenameaapp", &["htke"]),
    ("application/vnd.kidspiration", &["kia"]),
    ("application/vnd.kinar", &["kne", "knp"]),
    ("application/vnd.koan", &["skp", "skd", "skt", "skm"]),
    ("application/vnd.kodak-descriptor", &["sse"]),
    ("application/vnd.llamagraphics.life-balance.desktop", &["lbd"]),
    ("application/vnd.llamagraphics.life-balance.exchange+xml", &["lbe"]),
    ("application/vnd.lotus-1-2-3", &["wk1", "wk2", "wk3", "wk4", "123"]),
    ("application/vnd.lotus-1-2-3;version=2", &["wk1", "wk2"]),
    ("application/vnd.lotus-1-2-3;version=3", &["wk3"]),
    ("application/vnd.lotus-1-2-3;version=4", &["wk4"]),
    ("application/vnd.lotus-1-2-3;version=97+9.x", &["123"]),
    ("application/vnd.lotus-approach", &["apr"]),
    ("application/vnd.lotus-freelance", &["pre"]),
    ("application/vnd.lotus-notes", &["nsf"]),
    ("application/vnd.lotus-organizer", &["org"]),
    ("application/vnd.lotus-wordpro", &["lwp"]),
    ("application/vnd.macports.portpkg", &["portpkg"]),
    ("application/vnd.mcd", &["mcd"]),
    ("application/vnd.medcalcdata", &["mc1"]),
    ("application/vnd.mediastation.cdkey", &["cdkey"]),
    ("application/vnd.mfer", &["mwf"]),
    ("application/vnd.mfmp", &["mfm"]),
    ("application/vnd.micrografx.flo", &["flo"]),
    ("application/vnd.micrografx.igx", &["igx"]),
    ("application/vnd.mif", &["mif"]),
    ("application/vnd.mindjet.mindmanager", &["mmp", "mmap", "mmpt", "mmat", "mmmp", "mmas"]),
    ("application/vnd.mobius.daf", &["daf"]),
    ("application/vnd.mobius.dis", &["dis"]),
    ("application/vnd.mobius.mbk", &["mbk"]),
    ("application/vnd.mobius.mqy", &["mqy"]),
    ("application/vnd.mobius.msl", &["msl"]),
    ("application/vnd.mobius.plc", &["plc"]),
    ("application/vnd.mobius.txf", &["txf"]),
    ("application/vnd.mophun.application", &["mpn"]),
    ("application/vnd.mophun.certificate", &["mpc"]),
    ("application/vnd.mozilla.xul+xml", &["xul"]),
    ("application/vnd.ms-access", &["mdb", "mde", "accdb", "accde"]),
    ("application/vnd.ms-artgalry", &["cil"]),
    ("application/vnd.ms-cab-compressed", &["cab"]),
    ("application/vnd.ms-excel", &["xls", "xlm", "xla", "xlc", "xlt", "xlw", "xll", "xld"]),
    ("application/vnd.ms-excel.addin.macroenabled.12", &["xlam"]),
    ("application/vnd.ms-excel.sheet.binary.macroenabled.12", &["xlsb"]),
    ("application/vnd.ms-excel.sheet.macroenabled.12", &["xlsm"]),
    ("application/vnd.ms-excel.template.macroenabled.12", &["xltm"]),
    ("application/vnd.ms-fontobject", &["eot"]),
    ("application/vnd.ms-htmlhelp", &["chm"]),
    ("application/vnd.ms-ims", &["ims"]),
    ("application/vnd.ms-lrm", &["lrm"]),
    ("application/vnd.ms-outlook", &["msg"]),
    ("application/vnd.ms-outlook-pst", &["pst", "ost"]),
    ("application/vnd.ms-package.3dmanufacturing-3dmodel+xml", &["3mf"]),
    ("application/vnd.ms-pki.seccat", &["cat"]),
    ("application/vnd.ms-powerpoint", &["ppt", "ppz", "pps", "pot", "ppa"]),
    ("application/vnd.ms-powerpoint.addin.macroenabled.12", &["ppam"]),
    ("application/vnd.ms-powerpoint.presentation.macroenabled.12", &["pptm"]),
    ("application/vnd.ms-powerpoint.slide.macroenabled.12", &["sldm"]),
    ("application/vnd.ms-powerpoint.slideshow.macroenabled.12", &["ppsm"]),
    ("application/vnd.ms-powerpoint.template.macroenabled.12", &["potm"]),
    ("application/vnd.ms-project", &["mpp", "mpt"]),
    ("application/vnd.ms-visio.drawing", &["vsdx"]),
    ("application/vnd.ms-visio.drawing.macroEnabled.12", &["vsdm"]),
    ("application/vnd.ms-visio.stencil", &["vssx"]),
    ("application/vnd.ms-visio.stencil.macroEnabled.12", &["vssm"]),
    ("application/vnd.ms-visio.template", &["vstx"]),
    ("application/vnd.ms-visio.template.macroEnabled.12", &["vstm"]),
    ("application/vnd.ms-word.document.macroenabled.12", &["docm"]),
    ("application/vnd.ms-word.template.macroenabled.12", &["dotm"]),
    ("application/vnd.ms-works", &["wps", "wks", "wcm", "wdb"]),
    ("application/vnd.ms-wpl", &["wpl"]),
    ("application/vnd.ms-xpsdocument", &["xps"]),
    ("application/vnd.msa-disk-image", &["msa"]),
    ("application/vnd.mseq", &["mseq"]),
    ("application/vnd.musician", &["mus"]),
    ("application/vnd.muvee.style", &["msty"]),
    ("application/vnd.neurolanguage.nlu", &["nlu"]),
    ("application/vnd.noblenet-directory", &["nnd"]),
    ("application/vnd.noblenet-sealer", &["nns"]),
    ("application/vnd.noblenet-web", &["nnw"]),
    ("application/vnd.nokia.n-gage.data", &["ngdat"]),
    ("application/vnd.nokia.n-gage.symbian.install", &["n-gage"]),
    ("application/vnd.nokia.radio-preset", &["rpst"]),
    ("application/vnd.nokia.radio-presets", &["rpss"]),
    ("application/vnd.novadigm.edm", &["edm"]),
    ("application/vnd.novadigm.edx", &["edx"]),
    ("application/vnd.novadigm.ext", &["ext"]),
    ("application/vnd.oasis.opendocument.base", &["odb"]),
    ("application/vnd.oasis.opendocument.chart", &["odc"]),
    ("application/vnd.oasis.opendocument.chart-template", &["otc"]),
    ("application/vnd.oasis.opendocument.flat.presentation", &["fodp"]),
    ("application/vnd.oasis.opendocument.flat.spreadsheet", &["fods"]),
    ("application/vnd.oasis.opendocument.flat.text", &["fodt"]),
    ("application/vnd.oasis.opendocument.formula", &["odf"]),
    ("application/vnd.oasis.opendocument.formula-template", &["odft"]),
    ("application/vnd.oasis.opendocument.graphics", &["odg"]),
    ("application/vnd.oasis.opendocument.graphics-template", &["otg"]),
    ("application/vnd.oasis.opendocument.image", &["odi"]),
    ("application/vnd.oasis.opendocument.image-template", &["oti"]),
    ("application/vnd.oasis.opendocument.presentation", &["odp"]),
    ("application/vnd.oasis.opendocument.presentation-template", &["otp"]),
    ("application/vnd.oasis.opendocument.spreadsheet", &["ods"]),
    ("application/vnd.oasis.opendocument.spreadsheet-template", &["ots"]),
    ("application/vnd.oasis.opendocument.text", &["odt"]),
    ("application/vnd.oasis.opendocument.text-master", &["otm"]),
    ("application/vnd.oasis.opendocument.text-template", &["ott"]),
    ("application/vnd.oasis.opendocument.text-web", &["oth"]),
    ("application/vnd.olpc-sugar", &["xo"]),
    ("application/vnd.oma.dd2+xml", &["dd2"]),
    ("application/vnd.openofficeorg.autotext", &["bau"]),
    ("application/vnd.openofficeorg.extension", &["oxt"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.presentation", &["pptx", "thmx"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.slide", &["sldx"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.slideshow", &["ppsx"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.template", &["potx"]),
    ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &["xlsx"]),
    ("application/vnd.openxmlformats-officedocument.spreadsheetml.template", &["xltx"]),
    ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", &["docx"]),
    ("application/vnd.openxmlformats-officedocument.wordprocessingml.template", &["dotx"]),
    ("application/vnd.osgi.dp", &["dp"]),
    ("application/vnd.palm", &["pqa", "oprc"]),
    ("application/vnd.pg.format", &["str"]),
    ("application/vnd.pg.osasli", &["ei6"]),
    ("application/vnd.picsel", &["efif"]),
    ("application/vnd.pocketlearn", &["plf"]),
    ("application/vnd.powerbuilder6", &["pbd"]),
    ("application/vnd.previewsystems.box", &["box"]),
    ("application/vnd.proteus.magazine", &["mgz"]),
    ("application/vnd.publishare-delta-tree", &["qps"]),
    ("application/vnd.pvi.ptid1", &["ptid"]),
    ("application/vnd.quark.quarkxpress", &["qxd", "qxt", "qwd", "qwt", "qxl", "qxb"]),
    ("application/vnd.recordare.musicxml", &["mxl"]),
    ("application/vnd.recordare.musicxml+xml", &["musicxml"]),
    ("application/vnd.rim.cod", &["cod"]),
    ("application/vnd.rn-realmedia", &["rm"]),
    ("application/vnd.route66.link66+xml", &["link66"]),
    ("application/vnd.seemail", &["see"]),
    ("application/vnd.sema", &["sema"]),
    ("application/vnd.semd", &["semd"]),
    ("application/vnd.semf", &["semf"]),
    ("application/vnd.shana.informed.formdata", &["ifm"]),
    ("application/vnd.shana.informed.formtemplate", &["itp"]),
    ("application/vnd.shana.informed.interchange", &["iif"]),
    ("application/vnd.shana.informed.package", &["ipk"]),
    ("application/vnd.simtech-mindmapper", &["twd", "twds"]),
    ("application/vnd.smaf", &["mmf"]),
    ("application/vnd.smart.teacher", &["teacher"]),
    ("application/vnd.solent.sdkm+xml", &["sdkm", "sdkd"]),
    ("application/vnd.spotfire.dxp", &["dxp"]),
    ("application/vnd.spotfire.sfs", &["sfs"]),
    ("application/vnd.stardivision.calc", &["sdc"]),
    ("application/vnd.stardivision.draw", &["sda"]),
    ("application/vnd.stardivision.impress", &["sdd"]),
    ("application/vnd.stardivision.math", &["smf"]),
    ("application/vnd.stardivision.writer", &["sdw"]),
    ("application/vnd.stardivision.writer-global", &["sgl"]),
    ("application/vnd.sun.xml.calc", &["sxc"]),
    ("application/vnd.sun.xml.calc.template", &["stc"]),
    ("application/vnd.sun.xml.draw", &["sxd"]),
    ("application/vnd.sun.xml.draw.template", &["std"]),
    ("application/vnd.sun.xml.impress", &["sxi"]),
    ("application/vnd.sun.xml.impress.template", &["sti"]),
    ("application/vnd.sun.xml.math", &["sxm"]),
    ("application/vnd.sun.xml.writer", &["sxw"]),
    ("application/vnd.sun.xml.writer.global", &["sxg"]),
    ("application/vnd.sun.xml.writer.template", &["stw"]),
    ("application/vnd.sus-calendar", &["sus", "susp"]),
    ("application/vnd.svd", &["svd"]),
    ("application/vnd.symbian.install", &["sis", "sisx"]),
    ("application/vnd.syncml+xml", &["xsm"]),
    ("application/vnd.syncml.dm+wbxml", &["bdm"]),
    ("application/vnd.syncml.dm+xml", &["xdm"]),
    ("application/vnd.tao.intent-module-archive", &["tao"]),
    ("application/vnd.tcpdump.pcap", &["pcap", "cap", "dmp"]),
    ("application/vnd.tcpdump.pcapng", &["pcapng"]),
    ("application/vnd.tmobile-livetv", &["tmo"]),
    ("application/vnd.trid.tpt", &["tpt"]),
    ("application/vnd.triscape.mxs", &["mxs"]),
    ("application/vnd.trueapp", &["tra"]),
    ("application/vnd.ufdl", &["ufd", "ufdl"]),
    ("application/vnd.uiq.theme", &["utz"]),
    ("application/vnd.umajin", &["umj"]),
    ("application/vnd.unity", &["unityweb"]),
    ("application/vnd.uoml+xml", &["uoml"]),
    ("application/vnd.vcx", &["vcx"]),
    ("application/vnd.visio", &["vsd", "vst", "vss", "vsw"]),
    ("application/vnd.visionary", &["vis"]),
    ("application/vnd.vsf", &["vsf"]),
    ("application/vnd.wap.wbxml", &["wbxml"]),
    ("application/vnd.wap.wmlc", &["wmlc"]),
    ("application/vnd.wap.wmlscriptc", &["wmlsc"]),
    ("application/vnd.webturbo", &["wtb"]),
    ("application/vnd.wolfram.wl", &["wl"]),
    ("application/vnd.wordperfect", &["wpd", "wp", "wp5", "wp6", "w60", "wp61", "wpt"]),
    ("application/vnd.wqd", &["wqd"]),
    ("application/vnd.wt.stf", &["stf"]),
    ("application/vnd.xara", &["xar"]),
    ("application/vnd.xfdl", &["xfdl"]),
    ("application/vnd.yamaha.hv-dic", &["hvd"]),
    ("application/vnd.yamaha.hv-script", &["hvs"]),
    ("application/vnd.yamaha.hv-voice", &["hvp"]),
    ("application/vnd.yamaha.openscoreformat", &["osf"]),
    ("application/vnd.yamaha.openscoreformat.osfpvg+xml", &["osfpvg"]),
    ("application/vnd.yamaha.smaf-audio", &["saf"]),
    ("application/vnd.yamaha.smaf-phrase", &["spf"]),
    ("application/vnd.yellowriver-custom-menu", &["cmp"]),
    ("application/vnd.zul", &["zir", "zirz"]),
    ("application/vnd.zzazz.deck+xml", &["zaz"]),
    ("application/voicexml+xml", &["vxml"]),
    ("application/warc", &["warc"]),
    ("application/warc+gz", &["warc.gz"]),
    ("application/wasm", &["wasm"]),
    ("application/winhlp", &["hlp"]),
    ("application/wsdl+xml", &["wsdl"]),
    ("application/wspolicy+xml", &["wspolicy"]),
    ("application/x-7z-compressed", &["7z"]),
    ("application/x-abiword", &["abw"]),
    ("application/x-ace-compressed", &["ace"]),
    ("application/x-adobe-indesign", &["indd"]),
    ("application/x-adobe-indesign-interchange", &["inx"]),
    ("application/x-amf", &["amf"]),
    ("application/x-amiga-disk-format", &["adf"]),
    ("application/x-apple-diskimage", &["dmg"]),
    ("application/x-appleworks", &["cwk"]),
    ("application/x-archive", &["ar", "a"]),
    ("application/x-arj", &["arj"]),
    ("application/x-asprs", &["las", "laz"]),
    ("application/x-authorware-bin", &["aab", "x32", "u32", "vox"]),
    ("application/x-authorware-map", &["aam"]),
    ("application/x-authorware-seg", &["aas"]),
    ("application/x-axcrypt", &["axx"]),
    ("application/x-bat", &["bat", "cmd"]),
    ("application/x-bcpio", &["bcpio"]),
    ("application/x-bibtex-text-file", &["bib", "bibtex"]),
    ("application/x-bittorrent", &["torrent"]),
    ("application/x-brotli", &["br", "brotli"]),
    ("application/x-bzip", &["bz", "tbz"]),
    ("application/x-bzip2", &["bz2", "tbz2", "boz"]),
    ("application/x-cdf", &["cda"]),
    ("application/x-cdlink", &["vcd"]),
    ("application/x-chat", &["chat"]),
    ("application/x-chess-pgn", &["pgn"]),
    ("application/x-chrome-package", &["crx"]),
    ("application/x-compress", &["z"]),
    ("application/x-corelpresentations", &["shw"]),
    ("application/x-cpio", &["cpio"]),
    ("application/x-csh", &["csh", "tcsh"]),
    ("application/x-dbf", &["dbf", "dbase", "dbase3"]),
    ("application/x-dex", &["dex"]),
    ("application/x-director", &["dir", "dcr", "dxr", "cst", "cct", "cxt", "w3d", "fgd", "swa"]),
    ("application/x-doom", &["wad"]),
    ("application/x-dosexec", &["exe"]),
    ("application/x-dtbncx+xml", &["ncx"]),
    ("application/x-dtbook+xml", &["dtb"]),
    ("application/x-dtbresource+xml", &["res"]),
    ("application/x-dvd-ifo", &["ifo", "bup"]),
    ("application/x-dvi", &["dvi"]),
    ("application/x-elc", &["elc"]),
    ("application/x-endnote-refer", &["enw", "enr"]),
    ("application/x-endnote-style", &["ens"]),
    ("application/x-erdas-hfa", &["hfa"]),
    ("application/x-esri-layer", &["lyr"]),
    ("application/x-fictionbook+xml", &["fb2"]),
    ("application/x-filemaker", &["fp7"]),
    ("application/x-font-adobe-metric", &["afm", "acfm", "amfm"]),
    ("application/x-font-bdf", &["bdf"]),
    ("application/x-font-ghostscript", &["gsf"]),
    ("application/x-font-linux-psf", &["psf"]),
    ("application/x-font-otf", &["otf"]),
    ("application/x-font-pcf", &["pcf"]),
    ("application/x-font-printer-metric", &["pfm"]),
    ("application/x-font-snf", &["snf"]),
    ("application/x-font-ttf", &["ttf", "ttc"]),
    ("application/x-font-type1", &["pfa", "pfb"]),
    ("application/x-futuresplash", &["spl"]),
    ("application/x-geopackage", &["gpkg"]),
    ("application/x-geopackage; version=1.1Or1.0", &["gpkg"]),
    ("application/x-gnucash", &["gnucash"]),
    ("application/x-gnumeric", &["gnumeric"]),
    ("application/x-grib", &["grb", "grb1", "grb2"]),
    ("application/x-gtar", &["gtar"]),
    ("application/x-guitar-pro", &["gp4"]),
    ("application/x-hdf", &["hdf", "he5", "h5"]),
    ("application/x-ibooks+zip", &["ibooks"]),
    ("application/x-internet-archive", &["arc"]),
    ("application/x-iso9660-image", &["iso"]),
    ("application/x-itunes-ipa", &["ipa"]),
    ("application/x-java-jnilib", &["jnilib"]),
    ("application/x-java-jnlp-file", &["jnlp"]),
    ("application/x-java-keystore", &["jks"]),
    ("application/x-java-pack200", &["pack"]),
    ("application/x-jeol-jdf", &["jdf"]),
    ("application/x-killustrator", &["kil"]),
    ("application/x-latex", &["latex"]),
    ("application/x-lz4", &["lz4"]),
    ("application/x-lzip", &["lz"]),
    ("application/x-lzma", &["lzma"]),
    ("application/x-matlab-data", &["mat"]),
    ("application/x-memgraph", &["memgraph"]),
    ("application/x-mobipocket-ebook", &["prc", "mobi"]),
    ("application/x-ms-application", &["application"]),
    ("application/x-ms-asx", &["asx"]),
    ("application/x-ms-installer", &["msi", "msp", "mst"]),
    ("application/x-ms-wmd", &["wmd"]),
    ("application/x-ms-wmz", &["wmz"]),
    ("application/x-ms-xbap", &["xbap"]),
    ("application/x-msaccess", &["accdb", "mdb"]),
    ("application/x-msbinder", &["obd"]),
    ("application/x-mscardfile", &["crd"]),
    ("application/x-msclip", &["clp"]),
    ("application/x-msdownload", &["dll", "com"]),
    ("application/x-msmediaview", &["mvb", "m13", "m14"]),
    ("application/x-msmoney", &["mny"]),
    ("application/x-mspublisher", &["pub"]),
    ("application/x-msschedule", &["scd"]),
    ("application/x-msterminal", &["trm"]),
    ("application/x-mswrite", &["wri"]),
    ("application/x-mysql-misam-compressed-index", &["myi"]),
    ("application/x-mysql-misam-data", &["myd"]),
    ("application/x-nesrom", &["nes"]),
    ("application/x-netcdf", &["nc", "cdf"]),
    ("application/x-openscad", &["scad"]),
    ("application/x-parquet", &["parquet"]),
    ("application/x-pkcs12", &["p12", "pfx"]),
    ("application/x-pkcs7-certificates", &["p7b", "spc"]),
    ("application/x-pkcs7-certreqresp", &["p7r"]),
    ("application/x-project", &["mpx"]),
    ("application/x-prt", &["prt"]),
    ("application/x-quattro-pro", &["wq1", "wq2", "wkq", "qpw", "wb1", "wb2", "wb3"]),
    ("application/x-quattro-pro;version=1+5", &["wb1"]),
    ("application/x-quattro-pro;version=1-4", &["wq1", "wkq"]),
    ("application/x-quattro-pro;version=5", &["wq2", "wkq"]),
    ("application/x-quattro-pro;version=6", &["wb2"]),
    ("application/x-rar-compressed", &["rar"]),
    ("application/x-roxio-toast", &["toast"]),
    ("application/x-rpm", &["rpm"]),
    ("application/x-sas", &["sas"]),
    ("application/x-sas-access", &["sa7", "sas7bacs"]),
    ("application/x-sas-audit", &["st7", "sas7baud"]),
    ("application/x-sas-backup", &["sas7bbak"]),
    ("application/x-sas-catalog", &["sc7", "sas7bcat"]),
    ("application/x-sas-data", &["sd7", "sas7bdat"]),
    ("application/x-sas-data-index", &["si7", "sas7bndx"]),
    ("application/x-sas-data-v6", &["sd2"]),
    ("application/x-sas-dmdb", &["s7m", "sas7bdmd"]),
    ("application/x-sas-fdb", &["sf7", "sas7bfdb"]),
    ("application/x-sas-itemstor", &["sr7", "sas7bitm"]),
    ("application/x-sas-mddb", &["sm7", "sas7bmdb"]),
    ("application/x-sas-program-data", &["ss7", "sas7bpgm"]),
    ("application/x-sas-putility", &["sp7", "sas7bput"]),
    ("application/x-sas-transport", &["stx"]),
    ("application/x-sas-utility", &["su7", "sas7butl"]),
    ("application/x-sas-view", &["sv7", "sas7bvew"]),
    ("application/x-sas-xport", &["xpt", "xport"]),
    ("application/x-sfdu", &["sfdu"]),
    ("application/x-sh", &["sh", "bash"]),
    ("application/x-shapefile", &["shp"]),
    ("application/x-shar", &["shar"]),
    ("application/x-shockwave-flash", &["swf"]),
    ("application/x-sibelius", &["sib"]),
    ("application/x-silverlight-app", &["xap"]),
    ("application/x-snappy-framed", &["sz"]),
    ("application/x-spectrum-tzx", &["tzx"]),
    ("application/x-spss-sav", &["sav"]),
    ("application/x-staroffice-template", &["vor"]),
    ("application/x-stata-do", &["do"]),
    ("application/x-stata-dta", &["dta"]),
    ("application/x-stuffit", &["sit"]),
    ("application/x-stuffitx", &["sitx"]),
    ("application/x-subrip", &["srt"]),
    ("application/x-sv4cpio", &["sv4cpio"]),
    ("application/x-sv4crc", &["sv4crc"]),
    ("application/x-tar", &["tar"]),
    ("application/x-tex", &["tex"]),
    ("application/x-tex-tfm", &["tfm"]),
    ("application/x-tex-virtual-font", &["vf"]),
    ("application/x-texinfo", &["texinfo", "texi"]),
    ("application/x-tika-java-enterprise-archive", &["ear"]),
    ("application/x-tika-java-web-archive", &["war"]),
    ("application/x-tika-msworks-spreadsheet", &["xlr"]),
    ("application/x-tmx", &["tmx"]),
    ("application/x-uc2-compressed", &["uc2"]),
    ("application/x-ustar", &["ustar"]),
    ("application/x-vmdk", &["vmdk"]),
    ("application/x-wais-source", &["src"]),
    ("application/x-webarchive", &["webarchive"]),
    ("application/x-x509-ca-cert", &["pem"]),
    ("application/x-x509-cert", &["crt"]),
    ("application/x-x509-cert;format=der", &["der"]),
    ("application/x-x509-cert;format=pem", &["pem"]),
    ("application/x-xfig", &["fig"]),
    ("application/x-xliff+zip", &["xlz"]),
    ("application/x-xmind", &["xmind"]),
    ("application/x-xpinstall", &["xpi"]),
    ("application/x-xz", &["xz"]),
    ("application/x-zoo", &["zoo"]),
    ("application/xenc+xml", &["xenc"]),
    ("application/xhtml+xml", &["xhtml", "xhtml2", "xht"]),
    ("application/xliff+xml", &["xlf", "xliff"]),
    ("application/xml", &["xml", "xsl", "xsd"]),
    ("application/xml-dtd", &["dtd"]),
    ("application/xop+xml", &["xop"]),
    ("application/xquery", &["xq", "xquery"]),
    ("application/xslfo+xml", &["xslfo", "fo"]),
    ("application/xslt+xml", &["xslt"]),
    ("application/xspf+xml", &["xspf"]),
    ("application/xv+xml", &["mxml", "xhvml", "xvml", "xvm"]),
    ("application/yaml", &["yaml", "yml"]),
    ("application/zip", &["zip", "zipx"]),
    ("application/zstd", &["zst"]),
    ("audio/aac", &["aac"]),
    ("audio/ac3", &["ac3"]),
    ("audio/adpcm", &["adp"]),
    ("audio/amr", &["amr"]),
    ("audio/basic", &["au", "snd"]),
    ("audio/flac", &["flac"]),
    ("audio/midi", &["mid", "midi", "kar", "rmi"]),
    ("audio/mp4", &["mp4a", "m4a", "m4b"]),
    ("audio/mpc", &["mpc"]),
    ("audio/mpeg", &["mpga", "mp2", "mp2a", "mp3", "m2a", "m3a"]),
    ("audio/ogg", &["ogg", "oga", "opus"]),
    ("audio/opus", &["opus"]),
    ("audio/speex", &["spx"]),
    ("audio/vnd.adobe.soundbooth", &["asnd"]),
    ("audio/vnd.digital-winds", &["eol"]),
    ("audio/vnd.dts", &["dts"]),
    ("audio/vnd.dts.hd", &["dtshd"]),
    ("audio/vnd.lucent.voice", &["lvp"]),
    ("audio/vnd.ms-playready.media.pya", &["pya"]),
    ("audio/vnd.nuera.ecelp4800", &["ecelp4800"]),
    ("audio/vnd.nuera.ecelp7470", &["ecelp7470"]),
    ("audio/vnd.nuera.ecelp9600", &["ecelp9600"]),
    ("audio/vorbis", &["ogg"]),
    ("audio/x-aiff", &["aif", "aiff", "aifc"]),
    ("audio/x-caf", &["caf"]),
    ("audio/x-matroska", &["mka"]),
    ("audio/x-mod", &["mod"]),
    ("audio/x-mpegurl", &["m3u"]),
    ("audio/x-ms-wax", &["wax"]),
    ("audio/x-ms-wma", &["wma"]),
    ("audio/x-pn-realaudio", &["ram", "ra"]),
    ("audio/x-pn-realaudio-plugin", &["rmp"]),
    ("audio/x-psf", &["psf1", "psflib", "minipsf", "minipsf1", "gslib", "minigsf"]),
    ("audio/x-sap", &["sap"]),
    ("audio/x-wav", &["wav"]),
    ("chemical/x-cdx", &["cdx"]),
    ("chemical/x-cif", &["cif"]),
    ("chemical/x-cmdf", &["cmdf"]),
    ("chemical/x-cml", &["cml"]),
    ("chemical/x-csml", &["csml"]),
    ("chemical/x-pdb", &["pdb"]),
    ("chemical/x-xyz", &["xyz"]),
    ("font/otf", &["otf"]),
    ("font/ttf", &["ttf", "ttc"]),
    ("font/woff", &["woff"]),
    ("font/woff2", &["woff2"]),
    ("image/aces", &["exr"]),
    ("image/avif", &["avif"]),
    ("image/bmp", &["bmp", "dib"]),
    ("image/cgm", &["cgm"]),
    ("image/emf", &["emf"]),
    ("image/g3fax", &["g3"]),
    ("image/gif", &["gif"]),
    ("image/heic", &["heic"]),
    ("image/heif", &["heif"]),
    ("image/icns", &["icns"]),
    ("image/ief", &["ief"]),
    ("image/jp2", &["jp2"]),
    ("image/jpeg", &["jpg", "jpeg", "jpe", "jif", "jfif", "jfi"]),
    ("image/jpm", &["jpm", "jpgm"]),
    ("image/jpx", &["jpf"]),
    ("image/jxl", &["jxl"]),
    ("image/nitf", &["ntf", "nitf"]),
    ("image/png", &["png"]),
    ("image/prs.btif", &["btif"]),
    ("image/svg+xml", &["svg", "svgz"]),
    ("image/tiff", &["tiff", "tif"]),
    ("image/vnd.adobe.photoshop", &["psd", "psb"]),
    ("image/vnd.adobe.premiere", &["ppj"]),
    ("image/vnd.dgn", &["dgn", "dgnlib", "cel"]),
    ("image/vnd.djvu", &["djvu", "djv"]),
    ("image/vnd.dwg", &["dwg"]),
    ("image/vnd.dxb", &["dxb"]),
    ("image/vnd.dxf", &["dxf"]),
    ("image/vnd.fastbidsheet", &["fbs"]),
    ("image/vnd.fpx", &["fpx"]),
    ("image/vnd.fst", &["fst"]),
    ("image/vnd.fujixerox.edmics-mmr", &["mmr"]),
    ("image/vnd.fujixerox.edmics-rlc", &["rlc"]),
    ("image/vnd.microsoft.icon", &["ico"]),
    ("image/vnd.ms-modi", &["mdi"]),
    ("image/vnd.net-fpx", &["npx"]),
    ("image/vnd.wap.wbmp", &["wbmp"]),
    ("image/vnd.xiff", &["xif"]),
    ("image/vnd.zbrush.dcx", &["dcx"]),
    ("image/vnd.zbrush.pcx", &["pcx"]),
    ("image/webp", &["webp"]),
    ("image/wmf", &["wmf"]),
    ("image/x-3ds", &["3ds"]),
    ("image/x-bpg", &["bpg"]),
    ("image/x-canon-cr2", &["cr2"]),
    ("image/x-canon-cr3", &["cr3"]),
    ("image/x-cmu-raster", &["ras"]),
    ("image/x-cmx", &["cmx"]),
    ("image/x-dpx", &["dpx"]),
    ("image/x-emf-compressed", &["emz"]),
    ("image/x-freehand", &["fh", "fhc", "fh4", "fh40", "fh5", "fh50", "fh7", "fh8", "fh9", "fh10", "fh11", "fh12", "ft7", "ft8", "ft9", "ft10", "ft11", "ft12"]),
    ("image/x-jbig2", &["jb2", "jbig2"]),
    ("image/x-jp2-codestream", &["j2c"]),
    ("image/x-pict", &["pic", "pct", "pict"]),
    ("image/x-portable-anymap", &["pnm"]),
    ("image/x-portable-arbitrarymap", &["pam"]),
    ("image/x-portable-bitmap", &["pbm"]),
    ("image/x-portable-graymap", &["pgm"]),
    ("image/x-portable-pixmap", &["ppm"]),
    ("image/x-raw-adobe", &["dng"]),
    ("image/x-raw-canon", &["crw"]),
    ("image/x-raw-casio", &["bay"]),
    ("image/x-raw-epson", &["erf"]),
    ("image/x-raw-fuji", &["raf"]),
    ("image/x-raw-hasselblad", &["3fr"]),
    ("image/x-raw-imacon", &["fff"]),
    ("image/x-raw-kodak", &["k25", "kdc", "dcs", "drf"]),
    ("image/x-raw-leaf", &["mos"]),
    ("image/x-raw-logitech", &["pxn"]),
    ("image/x-raw-mamiya", &["mef"]),
    ("image/x-raw-minolta", &["mrw"]),
    ("image/x-raw-nikon", &["nef", "nrw"]),
    ("image/x-raw-olympus", &["orf"]),
    ("image/x-raw-panasonic", &["raw", "rw2"]),
    ("image/x-raw-pentax", &["ptx", "pef"]),
    ("image/x-raw-phaseone", &["iiq"]),
    ("image/x-raw-rawzor", &["rwz"]),
    ("image/x-raw-red", &["r3d"]),
    ("image/x-raw-sigma", &["x3f"]),
    ("image/x-raw-sony", &["arw", "srf", "sr2"]),
    ("image/x-rgb", &["rgb"]),
    ("image/x-tga", &["tga", "icb", "vda"]),
    ("image/x-xbitmap", &["xbm"]),
    ("image/x-xcf", &["xcf"]),
    ("image/x-xpixmap", &["xpm"]),
    ("image/x-xwindowdump", &["xwd"]),
    ("message/rfc822", &["eml", "mime"]),
    ("message/x-emlx", &["emlx"]),
    ("model/e57", &["e57"]),
    ("model/iges", &["igs", "iges"]),
    ("model/mesh", &["msh", "mesh", "silo"]),
    ("model/vnd.dwf", &["dwf"]),
    ("model/vnd.dwfx+xps", &["dwfx"]),
    ("model/vnd.gdl", &["gdl"]),
    ("model/vnd.gtw", &["gtw"]),
    ("model/vnd.mts", &["mts"]),
    ("model/vnd.vtu", &["vtu"]),
    ("model/vrml", &["wrl", "vrml"]),
    ("model/x.stl-binary", &["stl"]),
    ("multipart/related", &["mht", "mhtml"]),
    ("text/asp", &["asp"]),
    ("text/aspdotnet", &["aspx"]),
    ("text/calendar", &["ics", "ifb"]),
    ("text/css", &["css"]),
    ("text/csv", &["csv"]),
    ("text/html", &["html", "htm"]),
    ("text/iso19139+xml", &["iso19139"]),
    ("text/javascript", &["js", "mjs"]),
    ("text/markdown", &["md", "mdtext", "mkd", "markdown"]),
    ("text/plain", &["txt", "asc", "text", "def", "list", "in", "aart", "ac", "am", "apt", "bsh", "classpath", "cnd", "cwiki", "data", "dcl", "dsp", "dsw", "egrm", "ent", "ft", "fn", "fv", "grm", "g", "handlers", "htc", "ihtml", "jmx", "junit", "jx", "manifest", "m4", "mf", "meta", "mdo", "n3", "pen", "pod", "pom", "project", "rng", "rnx", "roles", "schemas", "tld", "types", "vm", "vsl", "wsdd", "xargs", "xcat", "xegrm", "xgrm", "xlex", "xlog", "xmap", "xroles", "xsamples", "xsp", "xtest", "xweb", "xwelcome"]),
    ("text/prs.lines.tag", &["dsc"]),
    ("text/richtext", &["rtx"]),
    ("text/sgml", &["sgml", "sgm"]),
    ("text/tab-separated-values", &["tsv"]),
    ("text/troff", &["t", "tr", "roff", "nroff", "man", "me", "ms"]),
    ("text/uri-list", &["uri", "uris", "urls"]),
    ("text/vcard", &["vcf"]),
    ("text/vnd.curl", &["curl"]),
    ("text/vnd.curl.dcurl", &["dcurl"]),
    ("text/vnd.curl.mcurl", &["mcurl"]),
    ("text/vnd.curl.scurl", &["scurl"]),
    ("text/vnd.fly", &["fly"]),
    ("text/vnd.fmi.flexstor", &["flx"]),
    ("text/vnd.graphviz", &["gv"]),
    ("text/vnd.in3d.3dml", &["3dml"]),
    ("text/vnd.in3d.spot", &["spot"]),
    ("text/vnd.iptc.anpa", &["anpa"]),
    ("text/vnd.sun.j2me.app-descriptor", &["jad"]),
    ("text/vnd.wap.wml", &["wml"]),
    ("text/vnd.wap.wmlscript", &["wmls"]),
    ("text/vtt", &["vtt"]),
    ("text/x-actionscript", &["as"]),
    ("text/x-ada", &["ada", "adb", "ads"]),
    ("text/x-applescript", &["applescript"]),
    ("text/x-asciidoc", &["asciidoc", "adoc", "ad", "ad.txt", "adoc.txt"]),
    ("text/x-aspectj", &["aj"]),
    ("text/x-assembly", &["s", "s", "asm"]),
    ("text/x-awk", &["awk"]),
    ("text/x-basic", &["bas", "bas", "bas"]),
    ("text/x-c++hdr", &["hpp", "hxx", "hh", "h", "h++", "hp", "hpp"]),
    ("text/x-c++src", &["cpp", "cxx", "cc", "c", "c++", "cpp"]),
    ("text/x-cgi", &["cgi"]),
    ("text/x-chdr", &["h"]),
    ("text/x-clojure", &["clj"]),
    ("text/x-cobol", &["cbl", "cbl", "cbl", "cob", "cob", "cob"]),
    ("text/x-coffeescript", &["coffee"]),
    ("text/x-coldfusion", &["cfm", "cfml", "cfc"]),
    ("text/x-common-lisp", &["cl", "jl", "lisp", "lsp"]),
    ("text/x-config", &["config", "conf", "cfg", "xconf"]),
    ("text/x-csharp", &["cs"]),
    ("text/x-csrc", &["c"]),
    ("text/x-d", &["d"]),
    ("text/x-diff", &["diff", "patch"]),
    ("text/x-eiffel", &["e"]),
    ("text/x-emacs-lisp", &["el"]),
    ("text/x-erlang", &["erl"]),
    ("text/x-expect", &["exp"]),
    ("text/x-forth", &["4th"]),
    ("text/x-fortran", &["f", "f", "for", "f77", "f90"]),
    ("text/x-go", &["go"]),
    ("text/x-groovy", &["groovy"]),
    ("text/x-haml", &["haml"]),
    ("text/x-haskell", &["hs", "lhs"]),
    ("text/x-haxe", &["hx"]),
    ("text/x-idl", &["idl"]),
    ("text/x-ini", &["ini"]),
    ("text/x-java-properties", &["properties"]),
    ("text/x-java-source", &["java"]),
    ("text/x-jsp", &["jsp"]),
    ("text/x-less", &["less"]),
    ("text/x-lex", &["l"]),
    ("text/x-log", &["log"]),
    ("text/x-lua", &["lua"]),
    ("text/x-ml", &["ml"]),
    ("text/x-modula", &["m3", "i3", "mg", "ig"]),
    ("text/x-objcsrc", &["m"]),
    ("text/x-ocaml", &["ocaml", "mli"]),
    ("text/x-pascal", &["p", "pp", "pas", "pas", "dpr"]),
    ("text/x-perl", &["pl", "pm", "al", "perl"]),
    ("text/x-php", &["php", "php3", "php4"]),
    ("text/x-prolog", &["pro"]),
    ("text/x-python", &["py"]),
    ("text/x-rexx", &["rexx"]),
    ("text/x-rsrc", &["r"]),
    ("text/x-rst", &["rest", "rst", "restx"]),
    ("text/x-ruby", &["rb"]),
    ("text/x-sass", &["sass"]),
    ("text/x-scala", &["scala"]),
    ("text/x-scheme", &["scm"]),
    ("text/x-scss", &["scss"]),
    ("text/x-sed", &["sed"]),
    ("text/x-setext", &["etx"]),
    ("text/x-sql", &["sql"]),
    ("text/x-stsrc", &["st"]),
    ("text/x-tcl", &["itk", "tcl", "tk"]),
    ("text/x-uuencode", &["uu"]),
    ("text/x-vbasic", &["cls", "cls", "cls", "frm", "frm", "frm"]),
    ("text/x-vbdotnet", &["vb"]),
    ("text/x-vbscript", &["vbs"]),
    ("text/x-vcalendar", &["vcs"]),
    ("text/x-vcard", &["vcf"]),
    ("text/x-verilog", &["v"]),
    ("text/x-vhdl", &["vhd", "vhdl"]),
    ("text/x-yacc", &["y"]),
    ("video/3gpp", &["3gp"]),
    ("video/3gpp2", &["3g2"]),
    ("video/h261", &["h261"]),
    ("video/h263", &["h263"]),
    ("video/h264", &["h264"]),
    ("video/iso.segment", &["m4s"]),
    ("video/jpeg", &["jpgv"]),
    ("video/mj2", &["mj2", "mjp2"]),
    ("video/mp4", &["mp4", "m4v", "mp4v", "mpg4"]),
    ("video/mpeg", &["mpeg", "mpg", "mpe", "m1v", "m2v"]),
    ("video/ogg", &["ogv"]),
    ("video/quicktime", &["qt", "mov"]),
    ("video/vnd.fvt", &["fvt"]),
    ("video/vnd.mpegurl", &["mxu", "m4u"]),
    ("video/vnd.ms-playready.media.pyv", &["pyv"]),
    ("video/vnd.vivo", &["viv"]),
    ("video/webm", &["webm"]),
    ("video/x-dirac", &["drc"]),
    ("video/x-f4v", &["f4v"]),
    ("video/x-flc", &["flc"]),
    ("video/x-fli", &["fli"]),
    ("video/x-flv", &["flv"]),
    ("video/x-jng", &["jng"]),
    ("video/x-m4v", &["m4v"]),
    ("video/x-matroska", &["mkv"]),
    ("video/x-mng", &["mng"]),
    ("video/x-ms-asf", &["asf"]),
    ("video/x-ms-wm", &["wm"]),
    ("video/x-ms-wmv", &["wmv"]),
    ("video/x-ms-wmx", &["wmx"]),
    ("video/x-ms-wvx", &["wvx"]),
    ("video/x-msvideo", &["avi"]),
    ("video/x-ogm", &["ogm"]),
    ("video/x-sgi-movie", &["movie"]),
    ("x-conference/x-cooltalk", &["ice"]),
];

#[rustfmt::skip]
pub static TYPE_ALIASES: &[(&str, &str)] = &[
    ("application/acad", "image/vnd.dwg"),
    ("application/autocad_dwg", "image/vnd.dwg"),
    ("application/bat", "application/x-bat"),
    ("application/binhex", "application/mac-binhex40"),
    ("application/cdr", "application/coreldraw"),
    ("application/dwg", "image/vnd.dwg"),
    ("application/font-woff", "font/woff"),
    ("application/font-woff2", "font/woff2"),
    ("application/gzip-compressed", "application/gzip"),
    ("application/gzipped", "application/gzip"),
    ("application/javascript", "text/javascript"),
    ("application/mac-binhex", "application/mac-binhex40"),
    ("application/matlab-mat", "application/x-matlab-data"),
    ("application/ms-tnef", "application/vnd.ms-tnef"),
    ("application/msexcel", "application/vnd.ms-excel"),
    ("application/msonenote", "application/onenote"),
    ("application/mspowerpoint", "application/vnd.ms-powerpoint"),
    ("application/pgp", "application/pgp-encrypted"),
    ("application/photoshop", "image/vnd.adobe.photoshop"),
    ("application/smil", "application/smil+xml"),
    ("application/vnd.ms-opentype", "application/x-font-otf"),
    ("application/vnd.ms-visio", "application/vnd.visio"),
    ("application/vnd.ms-word", "application/msword"),
    ("application/vnd.oasis.opendocument.database", "application/vnd.oasis.opendocument.base"),
    ("application/x-123", "application/vnd.lotus-1-2-3"),
    ("application/x-acad", "image/vnd.dwg"),
    ("application/x-arj-compressed", "application/x-arj"),
    ("application/x-autocad", "image/vnd.dwg"),
    ("application/x-cdr", "application/coreldraw"),
    ("application/x-coreldraw", "application/coreldraw"),
    ("application/x-dbm", "application/x-berkeley-db"),
    ("application/x-debian-package", "application/vnd.debian.binary-package"),
    ("application/x-deflate", "application/zlib"),
    ("application/x-dwg", "image/vnd.dwg"),
    ("application/x-emf", "image/emf"),
    ("application/x-frame", "application/vnd.mif"),
    ("application/x-gnumeric-spreadsheet", "application/x-gnumeric"),
    ("application/x-gunzip", "application/gzip"),
    ("application/x-gzip", "application/gzip"),
    ("application/x-gzip-compressed", "application/gzip"),
    ("application/x-httpd-jsp", "text/x-jsp"),
    ("application/x-java", "application/java-vm"),
    ("application/x-java-vm", "application/java-vm"),
    ("application/x-javascript", "text/javascript"),
    ("application/x-kchart", "application/vnd.kde.kchart"),
    ("application/x-koan", "application/vnd.koan"),
    ("application/x-kpresenter", "application/vnd.kde.kpresenter"),
    ("application/x-kspread", "application/vnd.kde.kspread"),
    ("application/x-kword", "application/vnd.kde.kword"),
    ("application/x-mif", "application/vnd.mif"),
    ("application/x-mimearchive", "multipart/related"),
    ("application/x-ms-emz", "image/x-emf-compressed"),
    ("application/x-msi", "application/x-ms-installer"),
    ("application/x-msmetafile", "image/wmf"),
    ("application/x-ogg", "audio/vorbis"),
    ("application/x-pdf", "application/pdf"),
    ("application/x-rar", "application/x-rar-compressed"),
    ("application/x-setupscript", "application/inf"),
    ("application/x-speex", "audio/speex"),
    ("application/x-tcl", "text/x-tcl"),
    ("application/x-troff", "text/troff"),
    ("application/x-troff-man", "text/troff"),
    ("application/x-troff-me", "text/troff"),
    ("application/x-troff-ms", "text/troff"),
    ("application/x-unix-archive", "application/x-archive"),
    ("application/x-vnd.oasis.opendocument.chart", "application/vnd.oasis.opendocument.chart"),
    ("application/x-vnd.oasis.opendocument.chart-template", "application/vnd.oasis.opendocument.chart-template"),
    ("application/x-vnd.oasis.opendocument.formula", "application/vnd.oasis.opendocument.formula"),
    ("application/x-vnd.oasis.opendocument.formula-template", "application/vnd.oasis.opendocument.formula-template"),
    ("application/x-vnd.oasis.opendocument.graphics", "application/vnd.oasis.opendocument.graphics"),
    ("application/x-vnd.oasis.opendocument.graphics-template", "application/vnd.oasis.opendocument.graphics-template"),
    ("application/x-vnd.oasis.opendocument.image", "application/vnd.oasis.opendocument.image"),
    ("application/x-vnd.oasis.opendocument.image-template", "application/vnd.oasis.opendocument.image-template"),
    ("application/x-vnd.oasis.opendocument.presentation", "application/vnd.oasis.opendocument.presentation"),
    ("application/x-vnd.oasis.opendocument.presentation-template", "application/vnd.oasis.opendocument.presentation-template"),
    ("application/x-vnd.oasis.opendocument.spreadsheet", "application/vnd.oasis.opendocument.spreadsheet"),
    ("application/x-vnd.oasis.opendocument.spreadsheet-template", "application/vnd.oasis.opendocument.spreadsheet-template"),
    ("application/x-vnd.oasis.opendocument.text", "application/vnd.oasis.opendocument.text"),
    ("application/x-vnd.oasis.opendocument.text-master", "application/vnd.oasis.opendocument.text-master"),
    ("application/x-vnd.oasis.opendocument.text-template", "application/vnd.oasis.opendocument.text-template"),
    ("application/x-vnd.oasis.opendocument.text-web", "application/vnd.oasis.opendocument.text-web"),
    ("application/x-vnd.sun.xml.writer", "application/vnd.sun.xml.writer"),
    ("application/x-windows-installer", "application/x-ms-installer"),
    ("application/x-wine-extension-inf", "application/inf"),
    ("application/x-x509-user-cert", "application/x-x509-cert"),
    ("application/x-xliff+xml", "application/xliff+xml"),
    ("application/x-xml", "application/xml"),
    ("application/x-yaml", "application/yaml"),
    ("application/x-yml", "application/yaml"),
    ("application/x-zip-compressed", "application/zip"),
    ("audio/aiff", "audio/x-aiff"),
    ("audio/vnd.wave", "audio/x-wav"),
    ("audio/wav", "audio/x-wav"),
    ("audio/wave", "audio/x-wav"),
    ("audio/x-aac", "audio/aac"),
    ("audio/x-flac", "audio/flac"),
    ("audio/x-m4a", "audio/mp4"),
    ("audio/x-mp4a", "audio/mp4"),
    ("audio/x-mpeg", "audio/mpeg"),
    ("audio/x-ogg-flac", "audio/x-oggflac"),
    ("audio/x-ogg-pcm", "audio/x-oggpcm"),
    ("audio/x-realaudio", "audio/x-pn-realaudio"),
    ("drawing/dwg", "image/vnd.dwg"),
    ("drawing/x-dwf", "model/vnd.dwf"),
    ("gzip/document", "application/gzip"),
    ("image/cdr", "application/coreldraw"),
    ("image/hevc", "image/heic"),
    ("image/hevc-sequence", "image/heic-sequence"),
    ("image/ntf", "image/nitf"),
    ("image/vnd.dgn;ver=8", "image/vnd.dgn;version=8"),
    ("image/x-bmp", "image/bmp"),
    ("image/x-cdr", "application/coreldraw"),
    ("image/x-dcx", "image/vnd.zbrush.dcx"),
    ("image/x-dwg", "image/vnd.dwg"),
    ("image/x-emf", "image/emf"),
    ("image/x-icon", "image/vnd.microsoft.icon"),
    ("image/x-jb2", "image/x-jbig2"),
    ("image/x-ms-bmp", "image/bmp"),
    ("image/x-pc-paintbrush", "image/vnd.zbrush.pcx"),
    ("image/x-pcx", "image/vnd.zbrush.pcx"),
    ("image/x-psd", "image/vnd.adobe.photoshop"),
    ("image/x-targa", "image/x-tga"),
    ("image/x-wmf", "image/wmf"),
    ("image/xcf", "image/x-xcf"),
    ("message/rfc2557", "multipart/related"),
    ("text/properties", "text/x-java-properties"),
    ("text/rss", "application/rss+xml"),
    ("text/rtf", "application/rtf"),
    ("text/vnd.yaml", "application/yaml"),
    ("text/x-asm", "text/x-assembly"),
    ("text/x-c", "text/x-csrc"),
    ("text/x-dtd", "application/xml-dtd"),
    ("text/x-java", "text/x-java-source"),
    ("text/x-markdown", "text/markdown"),
    ("text/x-properties", "text/x-java-properties"),
    ("text/x-tex", "application/x-tex"),
    ("text/x-texinfo", "application/x-texinfo"),
    ("text/x-web-markdown", "text/markdown"),
    ("text/x-yaml", "application/yaml"),
    ("text/x-yml", "application/yaml"),
    ("text/xml", "application/xml"),
    ("text/xml-external-parsed-entity", "application/xml-external-parsed-entity"),
    ("text/xsl", "application/xslt+xml"),
    ("text/yaml", "application/yaml"),
    ("video/avi", "video/x-msvideo"),
    ("video/jpm", "image/jpm"),
    ("video/msvideo", "video/x-msvideo"),
    ("video/x-daala", "video/daala"),
    ("video/x-ogg-rgb", "video/x-oggrgb"),
    ("video/x-ogg-uvs", "video/x-ogguvs"),
    ("video/x-ogg-yuv", "video/x-oggyuv"),
    ("video/x-theora", "video/theora"),
];

#[rustfmt::skip]
pub static TYPE_PARENTS: &[(&str, &[&str])] = &[
    ("application/atom+xml", &["application/xml"]),
    ("application/bizagi-modeler", &["application/zip"]),
    ("application/dash+xml", &["application/xml"]),
    ("application/dif+xml", &["application/xml"]),
    ("application/dita+xml;format=map", &["application/dita+xml"]),
    ("application/dita+xml;format=topic", &["application/dita+xml"]),
    ("application/dita+xml;format=val", &["application/dita+xml"]),
    ("application/gpx+xml", &["application/xml"]),
    ("application/hwp+zip", &["application/zip"]),
    ("application/illustrator", &["application/pdf"]),
    ("application/java-archive", &["application/zip"]),
    ("application/json", &["text/javascript"]),
    ("application/manifest+json", &["application/json"]),
    ("application/mathematica", &["text/plain"]),
    ("application/mbox", &["text/x-tika-text-based-message"]),
    ("application/mp4", &["application/quicktime"]),
    ("application/msword", &["application/x-tika-msoffice"]),
    ("application/onenote; format=package", &["application/vnd.ms-cab-compressed"]),
    ("application/onenote;format=one", &["application/onenote"]),
    ("application/onenote;format=onetoc2", &["application/onenote"]),
    ("application/oxps", &["application/x-tika-ooxml"]),
    ("application/rdf+xml", &["application/xml"]),
    ("application/relax-ng-compact-syntax", &["text/plain"]),
    ("application/rss+xml", &["application/xml"]),
    ("application/rtf", &["text/plain"]),
    ("application/sldworks", &["application/x-tika-msoffice"]),
    ("application/smil+xml", &["application/xml"]),
    ("application/ttml+xml", &["application/xml"]),
    ("application/vnd.adobe.indesign-idml-package", &["application/zip"]),
    ("application/vnd.adobe.xdp+xml", &["application/xml"]),
    ("application/vnd.adobe.xfdf", &["application/xml"]),
    ("application/vnd.android.package-archive", &["application/java-archive"]),
    ("application/vnd.apple.keynote", &["application/zip", "application/vnd.apple.iwork"]),
    ("application/vnd.apple.numbers", &["application/zip", "application/vnd.apple.iwork"]),
    ("application/vnd.apple.pages", &["application/zip", "application/vnd.apple.iwork"]),
    ("application/vnd.debian.binary-package", &["application/x-archive"]),
    ("application/vnd.etsi.asic-e+zip", &["application/zip"]),
    ("application/vnd.etsi.asic-s+zip", &["application/zip"]),
    ("application/vnd.google-apps.spreadsheet", &["application/json"]),
    ("application/vnd.google-earth.kml+xml", &["application/xml"]),
    ("application/vnd.google-earth.kmz", &["application/zip"]),
    ("application/vnd.iptc.g2.newsmessage+xml", &["application/xml"]),
    ("application/vnd.java.hprof.text", &["text/plain"]),
    ("application/vnd.lotus-1-2-3;version=2", &["application/vnd.lotus-1-2-3"]),
    ("application/vnd.lotus-1-2-3;version=3", &["application/vnd.lotus-1-2-3"]),
    ("application/vnd.lotus-1-2-3;version=4", &["application/vnd.lotus-1-2-3"]),
    ("application/vnd.lotus-1-2-3;version=97+9.x", &["application/vnd.lotus-1-2-3"]),
    ("application/vnd.mindjet.mindmanager", &["application/zip"]),
    ("application/vnd.ms-access", &["application/x-msaccess"]),
    ("application/vnd.ms-excel", &["application/x-ole-storage", "application/x-tika-msoffice"]),
    ("application/vnd.ms-excel.addin.macroenabled.12", &["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/vnd.ms-excel.sheet.macroenabled.12", "application/x-tika-ooxml"]),
    ("application/vnd.ms-excel.sheet.binary.macroenabled.12", &["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/x-tika-ooxml"]),
    ("application/vnd.ms-excel.sheet.macroenabled.12", &["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/x-tika-ooxml"]),
    ("application/vnd.ms-excel.template.macroenabled.12", &["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/vnd.ms-excel.sheet.macroenabled.12", "application/x-tika-ooxml"]),
    ("application/vnd.ms-outlook", &["application/x-tika-msoffice"]),
    ("application/vnd.ms-powerpoint", &["application/x-ole-storage", "application/x-tika-msoffice"]),
    ("application/vnd.ms-powerpoint.addin.macroenabled.12", &["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/vnd.ms-powerpoint.presentation.macroenabled.12", "application/x-tika-ooxml"]),
    ("application/vnd.ms-powerpoint.presentation.macroenabled.12", &["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/x-tika-ooxml"]),
    ("application/vnd.ms-powerpoint.slide.macroenabled.12", &["application/x-tika-ooxml"]),
    ("application/vnd.ms-powerpoint.slideshow.macroenabled.12", &["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/vnd.ms-powerpoint.presentation.macroenabled.12", "application/x-tika-ooxml"]),
    ("application/vnd.ms-powerpoint.template.macroenabled.12", &["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/vnd.ms-powerpoint.presentation.macroenabled.12", "application/x-tika-ooxml"]),
    ("application/vnd.ms-project", &["application/x-tika-msoffice"]),
    ("application/vnd.ms-visio.drawing", &["application/x-tika-visio-ooxml"]),
    ("application/vnd.ms-visio.drawing.macroEnabled.12", &["application/x-tika-visio-ooxml"]),
    ("application/vnd.ms-visio.stencil", &["application/x-tika-visio-ooxml"]),
    ("application/vnd.ms-visio.stencil.macroEnabled.12", &["application/x-tika-visio-ooxml"]),
    ("application/vnd.ms-visio.template", &["application/x-tika-visio-ooxml"]),
    ("application/vnd.ms-visio.template.macroEnabled.12", &["application/x-tika-visio-ooxml"]),
    ("application/vnd.ms-word.document.macroenabled.12", &["application/vnd.openxmlformats-officedocument.wordprocessingml.document", "application/x-tika-ooxml"]),
    ("application/vnd.ms-word.template.macroenabled.12", &["application/vnd.openxmlformats-officedocument.wordprocessingml.document", "application/vnd.ms-word.document.macroenabled.12", "application/x-tika-ooxml"]),
    ("application/vnd.ms-works", &["application/x-tika-msoffice"]),
    ("application/vnd.ms-xpsdocument", &["application/x-tika-ooxml"]),
    ("application/vnd.oasis.opendocument.chart", &["application/zip"]),
    ("application/vnd.oasis.opendocument.chart-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.flat.presentation", &["application/vnd.oasis.opendocument.tika.flat.document"]),
    ("application/vnd.oasis.opendocument.flat.spreadsheet", &["application/vnd.oasis.opendocument.tika.flat.document"]),
    ("application/vnd.oasis.opendocument.flat.text", &["application/vnd.oasis.opendocument.tika.flat.document"]),
    ("application/vnd.oasis.opendocument.formula", &["application/zip"]),
    ("application/vnd.oasis.opendocument.formula-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.graphics", &["application/zip"]),
    ("application/vnd.oasis.opendocument.graphics-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.image", &["application/zip"]),
    ("application/vnd.oasis.opendocument.image-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.presentation", &["application/zip"]),
    ("application/vnd.oasis.opendocument.presentation-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.spreadsheet", &["application/zip"]),
    ("application/vnd.oasis.opendocument.spreadsheet-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.text", &["application/zip"]),
    ("application/vnd.oasis.opendocument.text-master", &["application/zip"]),
    ("application/vnd.oasis.opendocument.text-template", &["application/zip"]),
    ("application/vnd.oasis.opendocument.text-web", &["application/zip"]),
    ("application/vnd.openofficeorg.autotext", &["application/zip"]),
    ("application/vnd.openofficeorg.extension", &["application/zip"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.presentation", &["application/zip", "application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.slide", &["application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.slideshow", &["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.presentationml.template", &["application/vnd.openxmlformats-officedocument.presentationml.presentation", "application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &["application/zip", "application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.spreadsheetml.template", &["application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", &["application/zip", "application/x-tika-ooxml"]),
    ("application/vnd.openxmlformats-officedocument.wordprocessingml.template", &["application/vnd.openxmlformats-officedocument.wordprocessingml.document", "application/x-tika-ooxml"]),
    ("application/vnd.stardivision.calc", &["application/x-tika-staroffice"]),
    ("application/vnd.stardivision.draw", &["application/x-tika-staroffice"]),
    ("application/vnd.stardivision.impress", &["application/x-tika-staroffice"]),
    ("application/vnd.stardivision.writer", &["application/x-tika-staroffice"]),
    ("application/vnd.visio", &["application/x-tika-msoffice"]),
    ("application/vnd.wolfram.wl", &["application/mathematica"]),
    ("application/x-adobe-indesign-interchange", &["application/xml"]),
    ("application/x-amf", &["application/xml"]),
    ("application/x-bat", &["text/plain"]),
    ("application/x-bibtex-text-file", &["text/plain"]),
    ("application/x-bzip2", &["application/x-bzip"]),
    ("application/x-corelpresentations", &["application/x-tika-msoffice"]),
    ("application/x-dosexec", &["application/x-msdownload"]),
    ("application/x-esri-layer", &["application/x-tika-msoffice"]),
    ("application/x-fictionbook+xml", &["application/xml"]),
    ("application/x-geopackage", &["application/x-sqlite3"]),
    ("application/x-geopackage; version=1.1Or1.0", &["application/x-sqlite3"]),
    ("application/x-gtar", &["application/x-tar"]),
    ("application/x-ibooks+zip", &["application/epub+zip"]),
    ("application/x-itunes-ipa", &["application/zip"]),
    ("application/x-java-jnilib", &["application/x-mach-o-universal"]),
    ("application/x-latex", &["application/x-tex"]),
    ("application/x-memgraph", &["application/x-bplist"]),
    ("application/x-ms-asx", &["application/xml"]),
    ("application/x-ms-installer", &["application/x-tika-msoffice"]),
    ("application/x-ms-wmz", &["application/gzip"]),
    ("application/x-mspublisher", &["application/x-tika-msoffice"]),
    ("application/x-mysql-misam-compressed-index", &["application/x-mysql-db"]),
    ("application/x-mysql-misam-data", &["application/x-mysql-db"]),
    ("application/x-openscad", &["text/plain"]),
    ("application/x-project", &["text/plain"]),
    ("application/x-quattro-pro", &["application/x-tika-msoffice"]),
    ("application/x-quattro-pro;version=1+5", &["application/x-quattro-pro"]),
    ("application/x-quattro-pro;version=1-4", &["application/x-quattro-pro"]),
    ("application/x-quattro-pro;version=5", &["application/x-quattro-pro"]),
    ("application/x-quattro-pro;version=6", &["application/x-quattro-pro"]),
    ("application/x-roxio-toast", &["application/x-iso9660-image"]),
    ("application/x-sas", &["text/plain"]),
    ("application/x-sfdu", &["text/plain"]),
    ("application/x-sh", &["text/plain"]),
    ("application/x-staroffice-template", &["application/x-tika-staroffice"]),
    ("application/x-subrip", &["text/plain"]),
    ("application/x-tex", &["text/plain"]),
    ("application/x-tika-java-enterprise-archive", &["application/java-archive"]),
    ("application/x-tika-java-web-archive", &["application/java-archive"]),
    ("application/x-tika-msworks-spreadsheet", &["application/vnd.ms-excel"]),
    ("application/x-tmx", &["application/xml"]),
    ("application/x-webarchive", &["application/x-bplist"]),
    ("application/x-x509-ca-cert", &["application/x-x509-cert;format=pem"]),
    ("application/x-x509-cert;format=der", &["application/x-x509-cert"]),
    ("application/x-x509-cert;format=pem", &["application/x-x509-cert"]),
    ("application/x-xliff+zip", &["application/zip"]),
    ("application/x-xmind", &["application/zip"]),
    ("application/xhtml+xml", &["application/xml"]),
    ("application/xliff+xml", &["application/xml"]),
    ("application/xml", &["text/plain"]),
    ("application/xml-dtd", &["text/plain"]),
    ("application/xquery", &["text/plain"]),
    ("application/xslfo+xml", &["application/xml"]),
    ("application/xslt+xml", &["application/xml"]),
    ("application/xspf+xml", &["application/xml"]),
    ("application/yaml", &["text/plain"]),
    ("audio/mp4", &["video/mp4"]),
    ("audio/ogg", &["application/ogg"]),
    ("audio/opus", &["audio/ogg"]),
    ("audio/speex", &["audio/ogg"]),
    ("audio/vorbis", &["audio/ogg"]),
    ("audio/x-matroska", &["application/x-matroska"]),
    ("audio/x-ms-wma", &["video/x-ms-asf"]),
    ("font/otf", &["font/ttf"]),
    ("image/jp2", &["image/x-jp2-container"]),
    ("image/jpm", &["image/x-jp2-container"]),
    ("image/jpx", &["image/x-jp2-container"]),
    ("image/svg+xml", &["application/xml"]),
    ("image/vnd.adobe.premiere", &["application/xml"]),
    ("image/x-canon-cr2", &["image/tiff"]),
    ("image/x-canon-cr3", &["video/quicktime"]),
    ("image/x-emf-compressed", &["application/gzip"]),
    ("image/x-portable-arbitrarymap", &["image/x-portable-anymap"]),
    ("image/x-portable-bitmap", &["image/x-portable-anymap"]),
    ("image/x-portable-graymap", &["image/x-portable-anymap"]),
    ("image/x-portable-pixmap", &["image/x-portable-anymap"]),
    ("image/x-raw-canon", &["image/tiff"]),
    ("image/x-raw-sony", &["image/tiff"]),
    ("image/x-xbitmap", &["text/x-c"]),
    ("message/rfc822", &["text/x-tika-text-based-message"]),
    ("message/x-emlx", &["text/x-tika-text-based-message"]),
    ("model/vnd.dwfx+xps", &["application/x-tika-ooxml"]),
    ("multipart/related", &["message/rfc822"]),
    ("text/asp", &["text/plain"]),
    ("text/aspdotnet", &["text/plain"]),
    ("text/calendar", &["text/plain"]),
    ("text/css", &["text/plain"]),
    ("text/csv", &["text/plain"]),
    ("text/iso19139+xml", &["application/xml"]),
    ("text/javascript", &["text/plain"]),
    ("text/markdown", &["text/x-web-markdown", "text/plain"]),
    ("text/vcard", &["text/plain"]),
    ("text/vnd.graphviz", &["text/plain"]),
    ("text/vtt", &["text/plain"]),
    ("text/x-actionscript", &["text/plain"]),
    ("text/x-ada", &["text/plain"]),
    ("text/x-applescript", &["text/plain"]),
    ("text/x-asciidoc", &["text/plain"]),
    ("text/x-aspectj", &["text/plain"]),
    ("text/x-assembly", &["text/plain"]),
    ("text/x-awk", &["text/plain"]),
    ("text/x-basic", &["text/plain"]),
    ("text/x-c++hdr", &["text/plain"]),
    ("text/x-c++src", &["text/plain"]),
    ("text/x-cgi", &["text/plain"]),
    ("text/x-chdr", &["text/plain"]),
    ("text/x-clojure", &["text/plain"]),
    ("text/x-cobol", &["text/plain"]),
    ("text/x-coffeescript", &["text/plain"]),
    ("text/x-coldfusion", &["text/plain"]),
    ("text/x-common-lisp", &["text/plain"]),
    ("text/x-config", &["text/plain"]),
    ("text/x-csharp", &["text/plain"]),
    ("text/x-csrc", &["text/plain"]),
    ("text/x-d", &["text/plain"]),
    ("text/x-diff", &["text/plain"]),
    ("text/x-eiffel", &["text/plain"]),
    ("text/x-emacs-lisp", &["text/plain"]),
    ("text/x-erlang", &["text/plain"]),
    ("text/x-expect", &["text/plain"]),
    ("text/x-forth", &["text/plain"]),
    ("text/x-fortran", &["text/plain"]),
    ("text/x-go", &["text/plain"]),
    ("text/x-groovy", &["text/plain"]),
    ("text/x-haml", &["text/plain"]),
    ("text/x-haskell", &["text/plain"]),
    ("text/x-haxe", &["text/plain"]),
    ("text/x-idl", &["text/plain"]),
    ("text/x-ini", &["text/plain"]),
    ("text/x-java-properties", &["text/plain"]),
    ("text/x-java-source", &["text/plain"]),
    ("text/x-jsp", &["text/plain"]),
    ("text/x-less", &["text/plain"]),
    ("text/x-lex", &["text/plain"]),
    ("text/x-log", &["text/plain"]),
    ("text/x-lua", &["text/plain"]),
    ("text/x-ml", &["text/plain"]),
    ("text/x-modula", &["text/plain"]),
    ("text/x-objcsrc", &["text/plain"]),
    ("text/x-ocaml", &["text/plain"]),
    ("text/x-pascal", &["text/plain"]),
    ("text/x-perl", &["text/plain"]),
    ("text/x-php", &["text/plain"]),
    ("text/x-prolog", &["text/plain"]),
    ("text/x-python", &["text/plain"]),
    ("text/x-rexx", &["text/plain"]),
    ("text/x-rsrc", &["text/plain"]),
    ("text/x-rst", &["text/plain"]),
    ("text/x-ruby", &["text/plain"]),
    ("text/x-sass", &["text/plain"]),
    ("text/x-scala", &["text/plain"]),
    ("text/x-scheme", &["text/plain"]),
    ("text/x-scss", &["text/plain"]),
    ("text/x-sed", &["text/plain"]),
    ("text/x-setext", &["text/plain"]),
    ("text/x-sql", &["text/plain"]),
    ("text/x-stsrc", &["text/plain"]),
    ("text/x-tcl", &["text/plain"]),
    ("text/x-vbasic", &["text/x-basic"]),
    ("text/x-vbdotnet", &["text/x-vbasic"]),
    ("text/x-vbscript", &["text/x-vbasic"]),
    ("text/x-vcalendar", &["text/plain"]),
    ("text/x-vcard", &["text/plain"]),
    ("text/x-verilog", &["text/plain"]),
    ("text/x-vhdl", &["text/plain"]),
    ("text/x-yacc", &["text/plain"]),
    ("video/iso.segment", &["video/quicktime"]),
    ("video/mj2", &["image/x-jp2-container"]),
    ("video/mp4", &["video/quicktime"]),
    ("video/ogg", &["application/ogg"]),
    ("video/quicktime", &["application/quicktime"]),
    ("video/webm", &["application/x-matroska"]),
    ("video/x-dirac", &["video/ogg"]),
    ("video/x-m4v", &["video/mp4"]),
    ("video/x-matroska", &["application/x-matroska"]),
    ("video/x-ms-wmv", &["video/x-ms-asf"]),
    ("video/x-ogm", &["video/ogg"]),
];

#[rustfmt::skip]
pub static ROOT_XML: &[(Option<&str>, &str, &str)] = &[
    (None, "ASX", "application/x-ms-asx"),
    (None, "BODY", "text/html"),
    (None, "DIF", "application/dif+xml"),
    (None, "FRAMESET", "text/html"),
    (None, "HTML", "text/html"),
    (None, "IFRAME", "text/html"),
    (None, "LINK", "text/html"),
    (None, "MD_metadata", "text/iso19139+xml"),
    (None, "ONIXMessage", "application/onix-message+xml"),
    (None, "P", "text/html"),
    (None, "PremiereData", "image/vnd.adobe.premiere"),
    (None, "RDF", "application/rdf+xml"),
    (None, "SCRIPT", "text/html"),
    (None, "Workbook", "application/vnd.ms-spreadsheetml"),
    (None, "amf", "application/x-amf"),
    (None, "asx", "application/x-ms-asx"),
    (None, "body", "text/html"),
    (None, "concept", "application/dita+xml;format=concept"),
    (None, "frameset", "text/html"),
    (None, "html", "text/html"),
    (None, "iframe", "text/html"),
    (None, "kml", "application/vnd.google-earth.kml+xml"),
    (None, "link", "text/html"),
    (None, "map", "application/dita+xml;format=map"),
    (None, "newsMessage", "application/vnd.iptc.g2.newsmessage+xml"),
    (None, "p", "text/html"),
    (None, "plist", "application/x-plist"),
    (None, "rss", "application/rss+xml"),
    (None, "script", "text/html"),
    (None, "smil", "application/smil+xml"),
    (None, "stata_dta", "application/x-stata-dta"),
    (None, "task", "application/dita+xml;format=task"),
    (None, "topic", "application/dita+xml;format=topic"),
    (None, "val", "application/dita+xml;format=val"),
    (None, "wordDocument", "application/vnd.ms-wordml"),
    (Some("http://developer.apple.com/namespaces/keynote2"), "presentation", "application/vnd.apple.keynote"),
    (Some("http://developer.apple.com/namespaces/ls"), "document", "application/vnd.apple.numbers"),
    (Some("http://developer.apple.com/namespaces/sl"), "document", "application/vnd.apple.pages"),
    (Some("http://docs.oasis-open.org/namespace"), "concept", "application/dita+xml;format=concept"),
    (Some("http://docs.oasis-open.org/namespace"), "map", "application/dita+xml;format=map"),
    (Some("http://docs.oasis-open.org/namespace"), "task", "application/dita+xml;format=task"),
    (Some("http://docs.oasis-open.org/namespace"), "topic", "application/dita+xml;format=topic"),
    (Some("http://docs.oasis-open.org/namespace"), "val", "application/dita+xml;format=val"),
    (Some("http://earth.google.com/kml/2.0"), "kml", "application/vnd.google-earth.kml+xml"),
    (Some("http://earth.google.com/kml/2.1"), "kml", "application/vnd.google-earth.kml+xml"),
    (Some("http://earth.google.com/kml/2.2"), "kml", "application/vnd.google-earth.kml+xml"),
    (Some("http://gcmd.gsfc.nasa.gov/Aboutus/xml/dif/"), "DIF", "application/dif+xml"),
    (Some("http://iptc.org/std/nar/2006-10-01/"), "newsMessage", "application/vnd.iptc.g2.newsmessage+xml"),
    (Some("http://ns.adobe.com/xdp/"), "xdp", "application/vnd.adobe.xdp+xml"),
    (Some("http://ns.adobe.com/xfdf/"), "xfdf", "application/vnd.adobe.xfdf"),
    (Some("http://ns.editeur.org/onix/3.0/reference"), "ONIXMessage", "application/onix-message+xml"),
    (Some("http://ns.editeur.org/onix/3.0/short"), "ONIXmessage", "application/onix-message+xml"),
    (Some("http://purl.org/atom/ns#"), "feed", "application/atom+xml"),
    (Some("http://schemas.microsoft.com/office/2006/xmlPackage"), "package", "application/vnd.ms-word2006ml"),
    (Some("http://schemas.microsoft.com/office/word/2003/wordml"), "wordDocument", "application/vnd.ms-wordml"),
    (Some("http://www.gribuser.ru/xml/fictionbook/2.0"), "FictionBook", "application/x-fictionbook+xml"),
    (Some("http://www.isotc211.org/2005/gmd"), "MD_metadata", "text/iso19139+xml"),
    (Some("http://www.opengis.net/kml/2.2"), "kml", "application/vnd.google-earth.kml+xml"),
    (Some("http://www.w3.org/1999/02/22-rdf-syntax-ns#"), "RDF", "application/rdf+xml"),
    (Some("http://www.w3.org/1999/XSL/Format"), "root", "application/xslfo+xml"),
    (Some("http://www.w3.org/1999/XSL/Transform"), "stylesheet", "application/xslt+xml"),
    (Some("http://www.w3.org/1999/xhtml"), "html", "application/xhtml+xml"),
    (Some("http://www.w3.org/2000/svg"), "svg", "image/svg+xml"),
    (Some("http://www.w3.org/2005/Atom"), "feed", "application/atom+xml"),
    (Some("http://www.w3.org/ns/ttml"), "tt", "application/ttml+xml"),
    (Some("http://xspf.org/ns/0/"), "playlist", "application/xspf+xml"),
    (Some("urn:oasis:names:tc:opendocument:xmlns:office:1.0"), "document", "application/vnd.oasis.opendocument.tika.flat.document"),
    (Some("urn:oasis:names:tc:xliff:document:1.2"), "xliff", "application/x-xliff+xml"),
    (Some("urn:schemas-microsoft-com:office:spreadsheet"), "Workbook", "application/vnd.ms-spreadsheetml"),
];

#[rustfmt::skip]
pub static MAGIC: &[MagicEntry] = &[
    MagicEntry { type_name: "application/vnd.ms-access", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01\x00\x00Standard Jet DB"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01\x00\x00Standard ACE DB"), children: &[] },
    ] },
    MagicEntry { type_name: "text/vcard", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BEGIN:VCARD"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.adobe.flash.movie", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FWS"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"CWS"), children: &[] },
    ] },
    MagicEntry { type_name: "font/otf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OTTO"), children: &[] },
    ] },
    MagicEntry { type_name: "font/ttf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/mpc", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MPCKSH"), children: &[] },
    ] },
    MagicEntry { type_name: "video/mp4", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypisom"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypM4V "), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-raw-sony", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"II*\x00"), children: &
      [
          Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"SONY"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MM\x00*"), children: &
      [
          Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"SONY"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/heic", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypheic"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heif", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmif1"), children: &[] },
    ] },
    MagicEntry { type_name: "image/avif", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypavis"), children: &[] },
    ] },
    MagicEntry { type_name: "image/avif", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypavif"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-x509-ca-cert", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN CERTIFICATE-----"), children: &[] },
    ] },
    MagicEntry { type_name: "application/pkcs8", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN PRIVATE KEY-----"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.dwg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC10"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/ogg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"vorbis"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/ogg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"OpusHead"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/vnd.adobe.photoshop", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"8BPS"), children: &[] },
    ] },
    MagicEntry { type_name: "application/xhtml+xml", rules: &
    [
        Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Xhtml, children: &[] },
    ] },
    MagicEntry { type_name: "text/html", rules: &
    [
        Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Html, children: &[] },
    ] },
    MagicEntry { type_name: "image/jpeg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xd8\xff"), children: &[] },
    ] },
    MagicEntry { type_name: "image/png", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x89PNG\x0d\x0a\x1a\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "image/gif", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"GIF87a"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"GIF89a"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-canon-cr2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MM\x00*"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"CR"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"II*\x00"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"CR"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MM\x00+"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"CR"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/tiff", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MM\x00*"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"II*\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MM\x00+"), children: &[] },
    ] },
    MagicEntry { type_name: "image/bmp", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BM"), children: &
      [
          Rule { offset: Offset::At(26), pattern: Pattern::Bytes(b"\x01\x00"), children: &
        [
            Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &
          [
              Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &
            [
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x00\x00"), children: &[] },
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x01\x00"), children: &[] },
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x04\x00"), children: &[] },
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x08\x00"), children: &[] },
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x10\x00"), children: &[] },
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x18\x00"), children: &[] },
                Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b" \x00"), children: &[] },
            ] },
              Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"\x00\x00\x00\x00"), children: &[] },
          ] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "image/vnd.adobe.photoshop", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"8BPS\x00\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"8BPS\x00\x02"), children: &[] },
    ] },
    MagicEntry { type_name: "image/webp", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"RIFF"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"WEBP"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/svg+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<svg"), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-msvideo", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"RIFF"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"AVI "), children: &[] },
      ] },
        Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"AVI "), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-ms-wmv", rules: &
    [
        Rule { offset: Offset::Range(0, 8192), pattern: Pattern::Bytes(b"W\x00i\x00n\x00d\x00o\x00w\x00s\x00 \x00M\x00e\x00d\x00i\x00a\x00 \x00V\x00i\x00d\x00e\x00o\x00"), children: &[] },
        Rule { offset: Offset::Range(0, 8192), pattern: Pattern::Bytes(b"V\x00C\x00-\x001\x00 \x00A\x00d\x00v\x00a\x00n\x00c\x00e\x00d\x00 \x00P\x00r\x00o\x00f\x00i\x00l\x00e\x00"), children: &[] },
        Rule { offset: Offset::Range(0, 8192), pattern: Pattern::Bytes(b"w\x00m\x00v\x002\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "video/mp4", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmp41"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmp42"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/mp4", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypM4A "), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypM4B "), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypF4A "), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypF4B "), children: &[] },
    ] },
    MagicEntry { type_name: "image/heic", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypheic"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypheix"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heic-sequence", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyphevc"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyphevx"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heif", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmif1"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heif-sequence", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmsf1"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-canon-cr3", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypcrx "), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-m4v", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypM4V "), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypM4VH"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypM4VP"), children: &[] },
    ] },
    MagicEntry { type_name: "video/quicktime", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"moov\x00"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"mdat\x00"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"free\x00"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"skip\x00"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"pnot\x00"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x08wide"), children: &[] },
    ] },
    MagicEntry { type_name: "video/mpeg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x01\xb3"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x01\xba"), children: &[] },
    ] },
    MagicEntry { type_name: "video/webm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1aE\xdf\xa3"), children: &
      [
          Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"B\x82"), children: &
        [
            Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"webm"), children: &
          [
              Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"V_VP8"), children: &[] },
              Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"V_VP9"), children: &[] },
              Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"V_AV1"), children: &[] },
          ] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-matroska", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1aE\xdf\xa3\x93B\x82\x88matroska"), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-flv", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FLV"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/mpeg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xf2"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xf3"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xf4"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xf5"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xf6"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xf7"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xfa"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xfb"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xfc"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xfd"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xe3"), children: &[] },
    ] },
    MagicEntry { type_name: "application/pdf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%PDF-"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf%PDF-"), children: &[] },
    ] },
    MagicEntry { type_name: "application/msword", rules: &
    [
        Rule { offset: Offset::At(2080), pattern: Pattern::Bytes(b"Microsoft Word 6.0 Document"), children: &[] },
        Rule { offset: Offset::At(2080), pattern: Pattern::Bytes(b"Documento Microsoft Word 6"), children: &[] },
        Rule { offset: Offset::At(2112), pattern: Pattern::Bytes(b"MSWordDoc"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"1\xbe\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PO^Q`"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe7\x00#"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xdb\xa5-\x00\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x94\xa6."), children: &[] },
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(1152, 4096), pattern: Pattern::Bytes(b"W\x00o\x00r\x00d\x00D\x00o\x00c\x00u\x00m\x00e\x00n\x00t"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.openxmlformats-officedocument.wordprocessingml.document", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::Range(30, 65536), pattern: Pattern::Bytes(b"[Content_Types].xml"), children: &
        [
            Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"word/"), children: &[] },
        ] },
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"_rels/.rels"), children: &
        [
            Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"word/"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-powerpoint", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(1152, 4096), pattern: Pattern::Bytes(b"P\x00o\x00w\x00e\x00r\x00P\x00o\x00i\x00n\x00t\x00 D\x00o\x00c\x00u\x00m\x00e\x00n\x00t"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.openxmlformats-officedocument.presentationml.presentation", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::Range(30, 65536), pattern: Pattern::Bytes(b"[Content_Types].xml"), children: &
        [
            Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"ppt/"), children: &[] },
        ] },
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"_rels/.rels"), children: &
        [
            Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"ppt/"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-tika-msworks-spreadsheet", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(1152, 4096), pattern: Pattern::Bytes(b"W\x00k\x00s\x00S\x00S\x00W\x00o\x00r\x00k\x00B\x00o\x00o\x00k"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-excel", rules: &
    [
        Rule { offset: Offset::At(2080), pattern: Pattern::Bytes(b"Microsoft Excel 5.0 Worksheet"), children: &[] },
        Rule { offset: Offset::At(2080), pattern: Pattern::Bytes(b"Foglio di lavoro Microsoft Exce"), children: &[] },
        Rule { offset: Offset::At(2114), pattern: Pattern::Bytes(b"Biff5"), children: &[] },
        Rule { offset: Offset::At(2121), pattern: Pattern::Bytes(b"Biff5"), children: &[] },
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(1152, 4096), pattern: Pattern::Bytes(b"W\x00o\x00r\x00k\x00b\x00o\x00o\x00k"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::Range(30, 65536), pattern: Pattern::Bytes(b"[Content_Types].xml"), children: &
        [
            Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"xl/"), children: &[] },
        ] },
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"_rels/.rels"), children: &
        [
            Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"xl/"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-endnote-refer", rules: &
    [
        Rule { offset: Offset::Range(0, 50), pattern: Pattern::Bytes(b"%A "), children: &
      [
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0a%D "), children: &
        [
            Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0a%T "), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-tmx", rules: &
    [
        Rule { offset: Offset::Range(0, 256), pattern: Pattern::Bytes(b"<tmx"), children: &[] },
    ] },
    MagicEntry { type_name: "image/svg+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<?xml"), children: &
      [
          Rule { offset: Offset::Range(21, 512), pattern: Pattern::Bytes(b"<svg"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/mbox", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"From "), children: &
      [
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aFrom: "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aDate: "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aSubject: "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aDelivered-To: "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aReceived: by "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aReceived: via "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aReceived: from "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aMime-Version: "), children: &[] },
          Rule { offset: Offset::Range(32, 256), pattern: Pattern::Bytes(b"\x0aX-"), children: &
        [
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aFrom: "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aDate: "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aSubject: "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aDelivered-To: "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aReceived: by "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aReceived: via "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aReceived: from "), children: &[] },
            Rule { offset: Offset::Range(32, 8192), pattern: Pattern::Bytes(b"\x0aMime-Version: "), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-bplist", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist\x00\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist@\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist10"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist15"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist16"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-dvd-ifo", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"DVDVIDEO-VTS"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"DVDVIDEO-VMG"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-ebu-stl", rules: &
    [
        Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"STL"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b".01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/svg+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<!DOCTYPE svg"), children: &
      [
          Rule { offset: Offset::Range(25, 1024), pattern: Pattern::Bytes(b"<svg"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "message/x-emlx", rules: &
    [
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aRelay-Version:"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0a#! rnews"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aN#! rnews"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aForward to"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aPipe to"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aReturn-Path:"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aFrom:"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aReceived:"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aMessage-ID:"), children: &[] },
        Rule { offset: Offset::Range(2, 9), pattern: Pattern::Bytes(b"\x0aDate:"), children: &[] },
    ] },
    MagicEntry { type_name: "image/svg+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<!--"), children: &
      [
          Rule { offset: Offset::Range(4, 1024), pattern: Pattern::Bytes(b"<svg"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/cbor", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xd9\xd9\xf7"), children: &[] },
    ] },
    MagicEntry { type_name: "application/coreldraw", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"RIFF"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"CDR"), children: &[] },
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"cdr"), children: &[] },
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"DES"), children: &[] },
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"des"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/timestamped-data", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"0"), children: &
      [
          Rule { offset: Offset::Range(2, 6), pattern: Pattern::Bytes(b"\x06\x0b*\x86H\x86\xf7\x0d\x01\x09\x10\x01\x1f"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.etsi.asic-e+zip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.etsi.asic-e+zip"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.etsi.asic-s+zip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.etsi.asic-s+zip"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-excel.sheet.2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09\x00\x04\x00"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x10\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00 \x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00@\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-excel.sheet.3", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09\x02\x06\x00"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x10\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00 \x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00@\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-excel.sheet.4", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09\x04\x06\x00"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x10\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00 \x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00@\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-excel.workspace.3", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09\x02\x06\x00"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-excel.workspace.4", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09\x04\x06\x00"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.tcpdump.pcap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xa1\xb2\xc3\xd4"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xd4\xc3\xb2\xa1"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.tcpdump.pcapng", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0a\x0d\x0d\x0a"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"\xa1\xb2\xc3\xd4"), children: &[] },
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"M<+\x1a"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/warc", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WARC/"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-activemime", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ActiveMime\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-axcrypt", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xc0\xb9\x07.O\x93\xf1F\xa0\x15y,\xa1\xd9\xe8!"), children: &
      [
          Rule { offset: Offset::At(17), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-bentley-besqlite", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"BeDb"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-bentley-localization", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"BeLn"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=btree;version=2", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x06\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x051b"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x06\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=btree;version=3", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x051b"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x08"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=btree;version=4", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x051b"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x09"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=hash;version=2", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x05\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x06\x15a"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x05\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=hash;version=3", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x07\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x06\x15a"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x07\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=hash;version=4", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x06\x15a"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x08"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=hash;version=5", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x06\x15a"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x00\x00\x09"), children: &[] },
      ] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-bplist", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"bplist"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.debian.binary-package", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"!<arch>\x0adebian-binary"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"!<arch>\x0adebian-split"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-esri-spatially-enabled-db", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"Esri"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-font-type1", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x80\x01"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00%!PS-AdobeFont"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%!PS-AdobeFont-1.0"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-fossil-checkout", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"\x0f\x05Q\x12"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-fossil-global-conf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"\x0f\x05Q\x13"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-fossil-repository", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"\x0f\x05Q\x11"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-geopackage", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"GPKG"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-geopackage; version=1.1Or1.0", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"GP10"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-httpresponse", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"HTTP/"), children: &
      [
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aCache-Control:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aContent-Type:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aContent-Length:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aContent-Disposition:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aDate:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aServer:"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-internet-archive", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"filedesc://"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-iso9660-image", rules: &
    [
        Rule { offset: Offset::At(32769), pattern: Pattern::Bytes(b"CD001"), children: &[] },
        Rule { offset: Offset::At(34817), pattern: Pattern::Bytes(b"CD001"), children: &[] },
        Rule { offset: Offset::At(36865), pattern: Pattern::Bytes(b"CD001"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-lz4", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x04\"M\x18"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x02!L\x18"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-universal", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xca\xfe\xba\xbe"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x03"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x04"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x08"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x09"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0a"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0b"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0c"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0d"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0e"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0f"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x10"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x11"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x12"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x13"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xbe\xba\xfe\xca"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x01\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x02\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x03\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x04\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x05\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x06\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x07\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0a\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0b\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0c\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0d\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0e\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0f\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x10\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x11\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x12\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x13\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xca\xfe\xba\xbf"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x03"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x04"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x08"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x09"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0a"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0b"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0c"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0d"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0e"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x0f"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x10"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x11"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x12"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00\x00\x13"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xbf\xba\xfe\xca"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x01\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x02\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x03\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x04\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x05\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x06\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x07\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0a\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0b\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0c\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0d\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0e\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x0f\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x10\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x11\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x12\x00\x00\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x13\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mbtiles", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"MPBX"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mobipocket-ebook", rules: &
    [
        Rule { offset: Offset::Range(0, 60), pattern: Pattern::Bytes(b"BOOKMOBI"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-monotone-source-repo", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"_MTN"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msaccess", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01\x00\x00Stan"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-msdownload;format=pe-arm7", rules: &
    [
        Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"pe\x00\x00"), children: &
      [
          Rule { offset: Offset::At(132), pattern: Pattern::Bytes(b"\xc4\x01"), children: &[] },
      ] },
        Rule { offset: Offset::At(240), pattern: Pattern::Bytes(b"pe\x00\x00"), children: &
      [
          Rule { offset: Offset::At(244), pattern: Pattern::Bytes(b"\xc4\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msdownload;format=pe-armLE", rules: &
    [
        Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"pe\x00\x00"), children: &
      [
          Rule { offset: Offset::At(132), pattern: Pattern::Bytes(b"\xc0\x01"), children: &[] },
      ] },
        Rule { offset: Offset::At(240), pattern: Pattern::Bytes(b"pe\x00\x00"), children: &
      [
          Rule { offset: Offset::At(244), pattern: Pattern::Bytes(b"\xc0\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msdownload;format=pe-itanium", rules: &
    [
        Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &
      [
          Rule { offset: Offset::At(132), pattern: Pattern::Bytes(b"\x00\x02"), children: &[] },
      ] },
        Rule { offset: Offset::At(240), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &
      [
          Rule { offset: Offset::At(244), pattern: Pattern::Bytes(b"\x00\x02"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msdownload;format=pe32", rules: &
    [
        Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &
      [
          Rule { offset: Offset::At(132), pattern: Pattern::Bytes(b"L\x01"), children: &[] },
      ] },
        Rule { offset: Offset::At(240), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &
      [
          Rule { offset: Offset::At(244), pattern: Pattern::Bytes(b"L\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msdownload;format=pe64", rules: &
    [
        Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &
      [
          Rule { offset: Offset::At(132), pattern: Pattern::Bytes(b"d\x86"), children: &[] },
      ] },
        Rule { offset: Offset::At(240), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &
      [
          Rule { offset: Offset::At(244), pattern: Pattern::Bytes(b"d\x86"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msmoney", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01\x00\x00MSISAM Database"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-rar-compressed;version=4", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Rar!\x1a\x07\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-rar-compressed;version=5", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Rar!\x1a\x07\x01\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-shapefile", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00'\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta;version=10", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta><header><release>114</release>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta;version=12", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta><header><release>115</release>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta;version=13", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta><header><release>117</release>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta;version=14", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta><header><release>118</release>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta;version=8", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta><header><release>113</release>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-texnicard", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &
      [
          Rule { offset: Offset::At(68), pattern: Pattern::Bytes(b"j\x03WD"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/opus", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"pusHead"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/speex", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"peex   "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/vorbis", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"vorbis"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/x-caf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"caff\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"caff\x00\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"caff\x00\x02"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"caff@\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"caff\x80\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-oggflac", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"LAC"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/x-oggpcm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"CM     "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/avif", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypavif"), children: &[] },
    ] },
    MagicEntry { type_name: "image/svg+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b" <svg"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0a<svg"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0d<svg"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0d\x0a<svg"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09<svg"), children: &[] },
    ] },
    MagicEntry { type_name: "message/news", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Path:"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Xref:"), children: &[] },
    ] },
    MagicEntry { type_name: "model/e57", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ASTM-E57"), children: &[] },
    ] },
    MagicEntry { type_name: "model/vnd.dwf;version=2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(DWF V00.22)"), children: &[] },
    ] },
    MagicEntry { type_name: "model/vnd.dwf;version=5", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(DWF V00.55)"), children: &[] },
    ] },
    MagicEntry { type_name: "model/vnd.dwf;version=6", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(DWF V06."), children: &
      [
          Rule { offset: Offset::At(11), pattern: Pattern::Bytes(b")PK"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "model/x.stl-ascii", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"solid "), children: &
      [
          Rule { offset: Offset::Range(7, 256), pattern: Pattern::Bytes(b"facet "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "multipart/related", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"From: <Saved by Windows Internet Explorer 8>"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"From: \"Saved by Internet Explorer 11\""), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MIME-Version: 1.0"), children: &
      [
          Rule { offset: Offset::Range(16, 512), pattern: Pattern::Bytes(b"\x0aContent-Type: multipart/related"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/3gpp", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3ge6"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3ge7"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gg6"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gp1"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gp2"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gp3"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gp4"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gp5"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gp6"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3gs7"), children: &[] },
    ] },
    MagicEntry { type_name: "video/3gpp2", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3g2a"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3g2b"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyp3g2c"), children: &[] },
    ] },
    MagicEntry { type_name: "video/daala", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"daala"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/theora", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"theora"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-dirac", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"BCD"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-oggrgb", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"RGB"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-ogguvs", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"VS "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-oggyuv", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"YUV"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-ogm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &
      [
          Rule { offset: Offset::At(29), pattern: Pattern::Bytes(b"ideo"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-bundle", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x08"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x08"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x08\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-core", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x04"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x04\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x04"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x04\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-dsym", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x0a"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x0a\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x0a"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x0a\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-dylib", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x06\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x06\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-dylib-stub", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x09"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x09"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x09\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-dylinker", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x07\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x07\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-executable", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x02\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x02\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-fvmlib", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x03"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x03\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x03"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x03\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-kext-bundle", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x0b"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x0b\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x0b"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x0b\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-object", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x01\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x01\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-mach-o-preload", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x05\x00\x00\x00"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x05\x00\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-msdownload;format=pe", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MZ"), children: &
      [
          Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &[] },
          Rule { offset: Offset::At(176), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &[] },
          Rule { offset: Offset::At(208), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &[] },
          Rule { offset: Offset::At(240), pattern: Pattern::Bytes(b"PE\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "text/x-robots", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &
      [
          Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"user-agent:"), children: &[] },
          Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"allow:"), children: &[] },
          Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"disallow:"), children: &[] },
          Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"sitemap:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0auser-agent:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aallow:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0adisallow:"), children: &[] },
          Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0asitemap:"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/applefile", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x05\x16\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/dash+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<MPD"), children: &[] },
    ] },
    MagicEntry { type_name: "application/dicom", rules: &
    [
        Rule { offset: Offset::At(128), pattern: Pattern::Bytes(b"DICM"), children: &[] },
    ] },
    MagicEntry { type_name: "application/epub+zip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/epub+zip"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/fits", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SIMPLE  =                    T"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SIMPLE  =                T"), children: &[] },
    ] },
    MagicEntry { type_name: "application/gpx+xml", rules: &
    [
        Rule { offset: Offset::Range(0, 4096), pattern: Pattern::Bytes(b"<gpx"), children: &[] },
    ] },
    MagicEntry { type_name: "application/java-vm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xca\xfe\xba\xbe"), children: &[] },
    ] },
    MagicEntry { type_name: "application/mac-binhex40", rules: &
    [
        Rule { offset: Offset::At(11), pattern: Pattern::Bytes(b"must be converted with BinHex"), children: &[] },
    ] },
    MagicEntry { type_name: "application/mathematica", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(**"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(* "), children: &[] },
    ] },
    MagicEntry { type_name: "application/msword", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::At(546), pattern: Pattern::Bytes(b"jbjb"), children: &[] },
          Rule { offset: Offset::At(546), pattern: Pattern::Bytes(b"bjbj"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/msword2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x9b\xa5"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xdb\xa5"), children: &[] },
    ] },
    MagicEntry { type_name: "application/msword5", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe7"), children: &[] },
    ] },
    MagicEntry { type_name: "application/octet-stream", rules: &
    [
        Rule { offset: Offset::At(10), pattern: Pattern::Bytes(b"# This is a shell archive"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1f\x1e"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1f\x1f"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\x1f"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\x1f"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x05\xcb"), children: &[] },
    ] },
    MagicEntry { type_name: "application/ogg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OggS"), children: &[] },
    ] },
    MagicEntry { type_name: "application/onenote;format=one", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xe4R\\{"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x8c\xd8"), children: &
        [
            Rule { offset: Offset::At(6), pattern: Pattern::Bytes(b"\xa7M"), children: &
          [
              Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"\xae\xb1Sx\xd0)\x96\xd3"), children: &[] },
          ] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/onenote;format=onetoc2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xa1/\xffC"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\xd9\xef"), children: &
        [
            Rule { offset: Offset::At(6), pattern: Pattern::Bytes(b"vL"), children: &
          [
              Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"\x9e\xe2\x10\xeaW\"v_"), children: &[] },
          ] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/pgp-encrypted", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x85"), children: &
      [
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\x03"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/pkcs7-mime", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"0"), children: &
      [
          Rule { offset: Offset::Range(2, 6), pattern: Pattern::Bytes(b"\x06\x0b*\x86H\x86\xf7\x0d\x01\x09\x10\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/pkcs7-signature", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN PKCS7"), children: &[] },
    ] },
    MagicEntry { type_name: "application/postscript", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%!"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x04%!"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xc5\xd0\xd3\xc6"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%!PS-Adobe-3.0 EPSF-3.0"), children: &[] },
    ] },
    MagicEntry { type_name: "application/rtf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"{\\rtf"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.android.axml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x03\x00\x08\x00"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"\x01\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.apple.mpegurl", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#EXTM3U"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.digilite.prolights", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x7f\x0cD+"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.fdf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%FDF-"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.iccprofile", rules: &
    [
        Rule { offset: Offset::At(36), pattern: Pattern::Bytes(b"acsp"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.java.hprof", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Hprof, children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.java.hprof.text", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::HprofText, children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.lotus-1-2-3;version=1", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x02\x00\x04\x04"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.lotus-1-2-3;version=2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x02\x00\x06\x04\x06\x00\x08\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.lotus-1-2-3;version=3", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x1a\x00\x00\x10\x04\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.lotus-1-2-3;version=4", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x1a\x00\x02\x10\x04\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.lotus-1-2-3;version=97+9.x", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x1a\x00\x03\x10\x04\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.lotus-wordpro", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WordPro\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WordPro\x0d\xfb"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.mif", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<MakerFile"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<MIFFile"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<MakerDictionary"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<MakerScreenFont"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<MML"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<Book"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<Maker"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-cab-compressed", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MSCF\x00\x00\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-cab-compressed", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MSCF"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-fontobject", rules: &
    [
        Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"\x02\x00\x02\x00"), children: &
      [
          Rule { offset: Offset::At(34), pattern: Pattern::Bytes(b"LP"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-htmlhelp", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ITSF"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-outlook-pst", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"!BDN"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"SM"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-tnef", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"x\x9f>\""), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.ms-works", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(1152, 4096), pattern: Pattern::Bytes(b"M\x00a\x00t\x00O\x00S\x00T"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.chart", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.chart"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.chart-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.chart-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.formula", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.formula"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.formula-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.formula-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.graphics", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.graphics"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.graphics-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.graphics-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.image", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.image"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.image-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.image-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.presentation", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.presentation"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.presentation-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.presentation-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.spreadsheet", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.spreadsheet"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.spreadsheet-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.spreadsheet-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.text", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.text"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.text-master", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.text-master"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.text-template", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.text-template"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.oasis.opendocument.text-web", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.oasis.opendocument.text-web"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.rn-realmedia", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b".RMF"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.stardivision.calc", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(2048, 2207), pattern: Pattern::Bytes(b"StarCalc"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.stardivision.draw", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(2048, 2207), pattern: Pattern::Bytes(b"StarDraw"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.stardivision.impress", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(2048, 2207), pattern: Pattern::Bytes(b"StarImpress"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.stardivision.writer", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &
      [
          Rule { offset: Offset::Range(2048, 2207), pattern: Pattern::Bytes(b"StarWriter"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.sun.xml.writer", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/vnd.sun.xml.writer"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.symbian.install", rules: &
    [
        Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"\x19\x04\x00\x10"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.wolfram.wl", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/env wolframscript"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.wordperfect", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"application/vnd.wordperfect;"), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.wordperfect;version=4.2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcb\x0a\x01"), children: &
      [
          Rule { offset: Offset::At(5), pattern: Pattern::Bytes(b"\xcb"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.wordperfect;version=5.0", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xffWPC"), children: &
      [
          Rule { offset: Offset::At(10), pattern: Pattern::Bytes(b"\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.wordperfect;version=5.1", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xffWPC"), children: &
      [
          Rule { offset: Offset::At(10), pattern: Pattern::Bytes(b"\x00\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.wordperfect;version=6.x", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xffWPC"), children: &
      [
          Rule { offset: Offset::At(10), pattern: Pattern::Bytes(b"\x02\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.xara", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"xar!"), children: &[] },
    ] },
    MagicEntry { type_name: "application/wasm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00asm"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"msa\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-7z-compressed", rules: &
    [
        Rule { offset: Offset::Range(0, 1), pattern: Pattern::Bytes(b"7z"), children: &
      [
          Rule { offset: Offset::Range(2, 5), pattern: Pattern::Bytes(b"\xbc\xaf'\x1c"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-adobe-indesign", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x06\x06\xed\xf5\xd8\x1dF\xe5\xbd1\xef\xe7\xfet\xb7\x1d"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-adobe-indesign-interchange", rules: &
    [
        Rule { offset: Offset::Range(0, 100), pattern: Pattern::Bytes(b"<?aid"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-amiga-disk-format", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"DOS"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x01"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x02"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x03"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x04"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x05"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x06"), children: &[] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x07"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-archive", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"=<ar>"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"!<arch>\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-arj", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"`\xea"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-asprs", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"LASF"), children: &
      [
          Rule { offset: Offset::At(24), pattern: Pattern::Bytes(b"\x01\x01"), children: &[] },
          Rule { offset: Offset::At(24), pattern: Pattern::Bytes(b"\x01\x02"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-atari-floppy-disk-image", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x96\x02"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x80\x00"), children: &
        [
            Rule { offset: Offset::At(11), pattern: Pattern::Bytes(b"\x00\x00\x00\x00"), children: &[] },
        ] },
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x01"), children: &
        [
            Rule { offset: Offset::At(11), pattern: Pattern::Bytes(b"\x00\x00\x00\x00"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-bat", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@echo off"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"rem "), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=btree", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x051b"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x051b"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"b1\x05\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=hash", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x06\x15a"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x06\x15a"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"a\x15\x06\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=log", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x88\x09\x04\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x88\x09\x04\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x04\x09\x88"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-berkeley-db;format=queue", rules: &
    [
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"S\"\x04\x00"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x04\"S"), children: &[] },
        Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"S\"\x04\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-bibtex-text-file", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"% BibTeX `"), children: &[] },
        Rule { offset: Offset::At(73), pattern: Pattern::Bytes(b"%%%  "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"% BibTeX standard bibliography "), children: &[] },
        Rule { offset: Offset::At(73), pattern: Pattern::Bytes(b"%%%  @BibTeX-style-file{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@article{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@book{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@inbook{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@incollection{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@inproceedings{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@manual{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@misc{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@preamble{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@phdthesis{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@string{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@techreport{"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"@unpublished{"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-bittorrent", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"d8:announce"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-cdf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"RIFF$\x00\x00\x00CDDAfmt \x18"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &[] },
    ] },
    MagicEntry { type_name: "application/x-chrome-package", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Cr24"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-compress", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1f\x9d"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-coredump", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x7fELF"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x04\x00"), children: &[] },
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x04"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-cpio", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xc7q"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"q\xc7"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"070707"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"070701"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"070702"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-dex", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"dex\x0a"), children: &
      [
          Rule { offset: Offset::At(7), pattern: Pattern::Bytes(b"\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-dvi", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xf7\x02"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xf7\x02"), children: &[] },
        Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"\x1b TeX output "), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-elc", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0a("), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b";ELC\x13\x00\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-elf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x7fELF"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-endnote-style", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x08"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00"), children: &
        [
            Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"RSFTSTYL"), children: &[] },
            Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"ENDNENFT"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-erdas-hfa", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"EHFA_HEADER_TAG"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-executable", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x7fELF"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x02\x00"), children: &[] },
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x02"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-filemaker", rules: &
    [
        Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"\xc0HBAM7"), children: &
      [
          Rule { offset: Offset::At(525), pattern: Pattern::Bytes(b"HBAM2101OCT99\xc1\x02H\x07Pro 7.0\xc0\xc0"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-foxmail", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x10\x10\x10\x10\x10\x10\x10\x11\x11\x11\x11\x11\x11S"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-gnumeric", rules: &
    [
        Rule { offset: Offset::At(39), pattern: Pattern::Bytes(b"=<gmr:Workbook"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-grib", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"GRIB"), children: &
      [
          Rule { offset: Offset::At(7), pattern: Pattern::Bytes(b"\x01"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"GRIB"), children: &
      [
          Rule { offset: Offset::At(7), pattern: Pattern::Bytes(b"\x02"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-gtar", rules: &
    [
        Rule { offset: Offset::At(257), pattern: Pattern::Bytes(b"ustar  \x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-guitar-pro", rules: &
    [
        Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"FICHIER GUITARE PRO "), children: &[] },
        Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"FICHIER GUITAR PRO "), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-hdf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0e\x03\x13\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x89HDF\x0d\x0a\x1a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-hwp", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"HWP Document File V"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-ibooks+zip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"mimetypeapplication/x-ibooks+zip"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-idl-save-file", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SR\x00\x04\x00\x00\x00\x0a\x00\x00\x04"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-isatab", rules: &
    [
        Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"Source Name"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-isatab-assay", rules: &
    [
        Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"Sample Name"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-isatab-investigation", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ONTOLOGY SOURCE REFERENCE"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-java-keystore", rules: &
    [
        Rule { offset: Offset::Range(0, 4), pattern: Pattern::Bytes(b"\xfe\xed\xfe\xed"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-jeol-jdf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"JEOL.NMR"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"RMN.LOEJ"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-jigdo", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"JigsawDownload template"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-kdelnk", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"[KDE Desktop Entry]"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"# KDE Config File"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-latex", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"% -*-latex-*-"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-lha", rules: &
    [
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lzs-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh -"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lhd-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh2-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh3-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh4-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh5-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh6-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh7-"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-lharc", rules: &
    [
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh0-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lh1-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lz4-"), children: &[] },
        Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"-lz5-"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-lzip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"LZIP"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mach-o", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xce"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xce\xfa\xed\xfe"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xed\xfa\xcf"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xcf\xfa\xed\xfe"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-matlab-data", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MATLAB"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mmm-digisonde", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x09<\x00"), children: &
      [
          Rule { offset: Offset::At(24), pattern: Pattern::Bytes(b"\x00\x00"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-ms-compress-szdd", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SZDD\x88\xf0'3A"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-msdownload", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MZ"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mswrite", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"1\xbe\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"2\xbe\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-nesrom", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"NES\x1a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-netcdf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"CDF\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"CDF\x02"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"CDF\x01"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-object", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x7fELF"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x01\x00"), children: &[] },
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x01"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-ole-storage", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-parquet", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PAR1"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-pds", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PDS_VERSION_ID"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-pkcs12", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"0"), children: &
      [
          Rule { offset: Offset::Range(2, 6), pattern: Pattern::Bytes(b"\x02\x01\x030"), children: &
        [
            Rule { offset: Offset::Range(7, 15), pattern: Pattern::Bytes(b"\x06\x09*\x86H\x86\xf7\x0d\x01\x07"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-project", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MPX,Microsoft Project for Windows,"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-prt", rules: &
    [
        Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"0M3C"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-quattro-pro;version=1+5", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x02\x00\x01\x10"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-quattro-pro;version=1-4", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x02\x00 Q"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-quattro-pro;version=5", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x02\x00!Q"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-quattro-pro;version=6", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x02\x00\x02\x10"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-rar-compressed", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Rar!"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Rar!\x1a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-rpm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xed\xab\xee\xdb"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sc", rules: &
    [
        Rule { offset: Offset::At(38), pattern: Pattern::Bytes(b"Spreadsheet"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sh", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!\x09/"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"eval \"exec"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sharedlib", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x7fELF"), children: &
      [
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x03\x00"), children: &[] },
          Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"\x00\x03"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-shockwave-flash", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FWS"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"CWS"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sibelius", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0fSIBELIUS"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-snappy-framed", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"sNaPpY"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-spectrum-tzx", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ZXTape!\x1a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-spss-sav", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"$FL2@(#)"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sqlite3", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SQLite format 3\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta><header><release>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stuffit", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"StuffIt"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-subrip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"1\x0a00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"1\x0d00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"1\x0d\x0a\x13\x03\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf1\x0a00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf1\x0d00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf1\x0d\x0a\x13\x03\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-tex", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\input"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\section"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\setlength"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\documentstyle"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\chapter"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\documentclass"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\relax"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\contentsline"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-tex-virtual-font", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xf7\xca"), children: &
      [
          Rule { offset: Offset::At(11), pattern: Pattern::Bytes(b"\xf3\x00"), children: &
        [
            Rule { offset: Offset::At(17), pattern: Pattern::Bytes(b"\x00\x10"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-texinfo", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\input texinfo"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-tika-ooxml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &
      [
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"[Content_Types].xml"), children: &[] },
          Rule { offset: Offset::At(30), pattern: Pattern::Bytes(b"_rels/.rels"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-uc2-compressed", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"UC2\x1a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-vhd", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"conectix"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-x509-cert;format=pem", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN CERTIFICATE-----"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-x509-dsa-parameters", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN DSA PARAMETERS-----"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-x509-ec-parameters", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN EC PARAMETERS-----"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-x509-key;format=pem", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN PRIVATE KEY-----"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN PUBLIC KEY-----"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN KEY-----"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN RSA KEY-----"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN RSA PRIVATE KEY-----"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN DSA KEY-----"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"-----BEGIN DSA PRIVATE KEY-----"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-xz", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfd7zXZ\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-zim", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ZIM\x04"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-zoo", rules: &
    [
        Rule { offset: Offset::At(20), pattern: Pattern::Bytes(b"\xdc\xa7\xc4\xfd"), children: &[] },
    ] },
    MagicEntry { type_name: "application/xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<?xml"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<?XML"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf<?xml"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xfe<\x00?\x00x\x00m\x00l\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xff\x00<\x00?\x00x\x00m\x00l"), children: &[] },
    ] },
    MagicEntry { type_name: "application/zip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x03\x04"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x05\x06"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PK\x07\x08"), children: &[] },
    ] },
    MagicEntry { type_name: "application/zstd", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(\xb5/\xfd"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/amr-wb", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!AMR-WB\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/prs.sid", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PSID"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/webm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1aE\xdf\xa3"), children: &
      [
          Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"B\x82"), children: &
        [
            Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"webm"), children: &
          [
              Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"A_VORBIS"), children: &[] },
              Rule { offset: Offset::Range(4, 4096), pattern: Pattern::Bytes(b"A_OPUS"), children: &[] },
          ] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "audio/flac", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"fLaC"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-mod", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Extended Module:"), children: &[] },
        Rule { offset: Offset::At(21), pattern: Pattern::Bytes(b"BMOD2STM"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"M.K."), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"M!K!"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"FLT4"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"FLT8"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"4CHN"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"6CHN"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"8CHN"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"CD81"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"OKTA"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"16CN"), children: &[] },
        Rule { offset: Offset::At(1080), pattern: Pattern::Bytes(b"32CN"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"IMPM"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-mpegurl", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#EXTM3U\x0d\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-ms-wma", rules: &
    [
        Rule { offset: Offset::Range(0, 8192), pattern: Pattern::Bytes(b"W\x00i\x00n\x00d\x00o\x00w\x00s\x00 \x00M\x00e\x00d\x00i\x00a\x00 \x00A\x00u\x00d\x00i\x00o\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-pn-realaudio", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b".ra\xfd"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-psf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"PSF"), children: &
      [
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\x01"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\x02"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\x11"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\x12"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\x13"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"!"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"\""), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"#"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"A"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/x-sap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SAP\x0d\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "chemical/x-cdx", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"VjCD0100"), children: &[] },
    ] },
    MagicEntry { type_name: "font/woff", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"wOFF"), children: &[] },
    ] },
    MagicEntry { type_name: "font/woff2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"wOF2"), children: &[] },
    ] },
    MagicEntry { type_name: "image/aces", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"v/1\x01\x02\x00\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"v/1\x01\x02\x04\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "image/cgm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BEGMF"), children: &[] },
    ] },
    MagicEntry { type_name: "image/emf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x01\x00\x00\x00"), children: &
      [
          Rule { offset: Offset::At(40), pattern: Pattern::Bytes(b" EMF"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/fits", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SIMPLE  =  "), children: &[] },
    ] },
    MagicEntry { type_name: "image/heic", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypheic"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypheix"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heic-sequence", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyphevc"), children: &[] },
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftyphevx"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heif", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmif1"), children: &[] },
    ] },
    MagicEntry { type_name: "image/heif-sequence", rules: &
    [
        Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"ftypmsf1"), children: &[] },
    ] },
    MagicEntry { type_name: "image/icns", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"icns"), children: &[] },
    ] },
    MagicEntry { type_name: "image/jp2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a"), children: &
      [
          Rule { offset: Offset::At(20), pattern: Pattern::Bytes(b"jp2 "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/jpm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a"), children: &
      [
          Rule { offset: Offset::At(20), pattern: Pattern::Bytes(b"jpm "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/jpx", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a"), children: &
      [
          Rule { offset: Offset::At(20), pattern: Pattern::Bytes(b"jpx "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/jxl", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\x0a"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x0cJXL \x0d\x0a\x87\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "image/nitf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"NITF01.10"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"NITF02.000"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"NITF02.100"), children: &[] },
    ] },
    MagicEntry { type_name: "image/svg+xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<svg"), children: &
      [
          Rule { offset: Offset::Range(5, 256), pattern: Pattern::Bytes(b"http://www.w3.org/2000/svg"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/vnd.djvu", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AT&TFORM"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.dwg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MC0.0"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC1.2"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC1.40"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC1.50"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC2.10"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC2.21"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AC2.22"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.dxb", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AutoCAD DXB 1.0\x0d\x0a0x1A00"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.dxf;format=binary", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AutoCAD Binary DXF\x0d\x0a0x1A00"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.microsoft.icon", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BA(\x00\x00\x00.\x00\x00\x00\x00\x00\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x01\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.ms-modi", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"EP*\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.zbrush.dcx", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xb1h\xde:"), children: &[] },
    ] },
    MagicEntry { type_name: "image/wmf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xd7\xcd\xc6\x9a\x00\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x01\x00\x09\x00\x00\x03"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-3ds", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MM"), children: &
      [
          Rule { offset: Offset::At(6), pattern: Pattern::Bytes(b"\x02\x00\x0a\x00\x00\x00"), children: &
        [
            Rule { offset: Offset::At(16), pattern: Pattern::Bytes(b"=="), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "image/x-bpg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BPG\xfb"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-dpx", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SDPX"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"XPDS"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-freehand", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AGD2"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AGD3"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"AGD4"), children: &[] },
        Rule { offset: Offset::Range(0, 24), pattern: Pattern::Bytes(b"FreeHand10"), children: &[] },
        Rule { offset: Offset::Range(0, 24), pattern: Pattern::Bytes(b"FreeHand11"), children: &[] },
        Rule { offset: Offset::Range(0, 24), pattern: Pattern::Bytes(b"FreeHand12"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-jbig2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x97JB2\x0d\x0a\x1a\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-jp2-container", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-niff", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"IIN1"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-os2-graphics; charset=binary", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BA"), children: &
      [
          Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"BM"), children: &[] },
          Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"CI"), children: &[] },
          Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"IC"), children: &[] },
          Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"CP"), children: &[] },
          Rule { offset: Offset::At(14), pattern: Pattern::Bytes(b"PT"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/x-pict", rules: &
    [
        Rule { offset: Offset::At(522), pattern: Pattern::Bytes(b"\x00\x11\x02\xff\x0c\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-portable-arbitrarymap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"P7"), children: &
      [
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0a"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0d"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b" "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/x-portable-bitmap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"P1"), children: &
      [
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0a"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0d"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b" "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/x-portable-graymap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"P2"), children: &
      [
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0a"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0d"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b" "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/x-portable-pixmap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"P3"), children: &
      [
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0a"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"\x0d"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b" "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "image/x-raw-canon", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"II\x1a\x00\x00\x00HEAPCCDR"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-raw-olympus", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"IIRO"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-rgb", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x01\xda\x01\x01\x00\x03"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-xbitmap", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/* XPM"), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-xcf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"gimp xcf "), children: &[] },
    ] },
    MagicEntry { type_name: "message/news", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Article"), children: &[] },
    ] },
    MagicEntry { type_name: "message/rfc822", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Relay-Version:"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! rnews"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"N#! rnews"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Forward to"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Pipe to"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Return-Path:"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Message-ID:"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"X-Mailer:"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"X-Notes-Item:"), children: &
      [
          Rule { offset: Offset::Range(0, 8192), pattern: Pattern::Bytes(b"Message-ID:"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "model/vnd.dwf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(DWF V"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"."), children: &
        [
            Rule { offset: Offset::At(11), pattern: Pattern::Bytes(b")"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "multipart/appledouble", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x05\x16\x07"), children: &[] },
    ] },
    MagicEntry { type_name: "text/calendar", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BEGIN:VCALENDAR"), children: &
      [
          Rule { offset: Offset::Range(15, 360), pattern: Pattern::Bytes(b"\x0aVERSION:2.0"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "text/javascript", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/* jQuery "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/*! jQuery "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/*!"), children: &
      [
          Rule { offset: Offset::Range(4, 8), pattern: Pattern::Bytes(b"* jQuery "), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"(function(e,undefined){"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"!function(window,undefined){"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/*  Prototype JavaScript "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"var Prototype={"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"function $w(t){"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/** @license React"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/**"), children: &
      [
          Rule { offset: Offset::Range(4, 8), pattern: Pattern::Bytes(b"* React "), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "text/troff", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b".\\\""), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"'\\\""), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"'.\\\""), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\\\""), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"'''"), children: &[] },
    ] },
    MagicEntry { type_name: "text/vnd.iptc.anpa", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x16\x16\x01"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-awk", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/bin/gawk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /bin/gawk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/gawk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /usr/bin/gawk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/local/bin/gawk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /usr/local/bin/gawk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/bin/awk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /bin/awk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/awk"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /usr/bin/awk"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-diff", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"diff "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"*** "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Only in "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Common subdirectories: "), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Index:"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-jsp", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<%@"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<%--"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-matlab", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"function ["), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-perl", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"eval \"exec /usr/local/bin/perl"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/bin/perl"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/bin/env perl"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/perl"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/local/bin/perl"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-php", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<?php"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-python", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"eval \"exec /bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /usr/bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"eval \"exec /usr/bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/local/bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#! /usr/local/bin/python"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"eval \"exec /usr/local/bin/python"), children: &[] },
        Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"/bin/env python"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-vcalendar", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BEGIN:VCALENDAR"), children: &
      [
          Rule { offset: Offset::Range(15, 30), pattern: Pattern::Bytes(b"VERSION:1.0"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "text/x-vcard", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BEGIN:VCARD"), children: &[] },
    ] },
    MagicEntry { type_name: "video/mj2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a"), children: &
      [
          Rule { offset: Offset::At(20), pattern: Pattern::Bytes(b"mjp2"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "video/x-jng", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x8bJNG"), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-mng", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x8aMNG"), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-ms-asf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"0&\xb2u"), children: &[] },
    ] },
    MagicEntry { type_name: "video/x-sgi-movie", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MOVI\x00"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MOVI\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MOVI\x02"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MOVI\xfe"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MOVI\xff"), children: &[] },
    ] },
    MagicEntry { type_name: "application/gzip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1f\x8b"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1f\x8b"), children: &[] },
    ] },
    MagicEntry { type_name: "application/zlib", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"x\x01"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"x^"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"x\x9c"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"x\xda"), children: &[] },
    ] },
    MagicEntry { type_name: "image/bmp", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BM"), children: &
      [
          Rule { offset: Offset::At(26), pattern: Pattern::Bytes(b"\x01\x00"), children: &
        [
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x00\x00"), children: &[] },
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x01\x00"), children: &[] },
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x04\x00"), children: &[] },
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x08\x00"), children: &[] },
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x10\x00"), children: &[] },
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b"\x18\x00"), children: &[] },
            Rule { offset: Offset::At(28), pattern: Pattern::Bytes(b" \x00"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "message/rfc822", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &
      [
          Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &
        [
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Content-ID:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Content-Location:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Content-Transfer-Encoding:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Content-Type:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Date:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Delivered-To:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"From:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Message-ID:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MIME-Version:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Received:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Relay-Version:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Return-Path:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Sent:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Status:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"Subject:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"To:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"User-Agent:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"X-Mailer:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"X-Originating-IP:"), children: &[] },
            Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf"), children: &
          [
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Content-ID:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Content-Location:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Content-Transfer-Encoding:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Content-Type:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Date:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Delivered-To:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"From:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Message-ID:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"MIME-Version:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Received:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Relay-Version:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Return-Path:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Sent:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Status:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"Subject:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"To:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"User-Agent:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"X-Mailer:"), children: &[] },
              Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"X-Originating-IP:"), children: &[] },
          ] },
        ] },
          Rule { offset: Offset::At(0), pattern: Pattern::Never, children: &
        [
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aContent-ID:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aContent-Location:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aContent-Transfer-Encoding:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aContent-Type:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aDate:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aDelivered-To:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aFrom:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aMIME-Version:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aReceived:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aRelay-Version:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aReturn-Path:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aSent:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aStatus:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aSubject:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aTo:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aUser-Agent:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aX-Mailer:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aX-Originating-IP:"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aDKIM-"), children: &[] },
            Rule { offset: Offset::Range(0, 1024), pattern: Pattern::Bytes(b"\x0aARC-"), children: &[] },
        ] },
      ] },
    ] },
    MagicEntry { type_name: "application/pdf", rules: &
    [
        Rule { offset: Offset::Range(0, 128), pattern: Pattern::Bytes(b"%%"), children: &
      [
          Rule { offset: Offset::Range(1, 512), pattern: Pattern::Bytes(b"%PDF-1."), children: &[] },
      ] },
        Rule { offset: Offset::Range(0, 128), pattern: Pattern::Bytes(b"%%"), children: &
      [
          Rule { offset: Offset::Range(1, 512), pattern: Pattern::Bytes(b"%PDF-2."), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/vnd.wordperfect", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xffWPC"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-bzip", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"BZ0"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-bzip2", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bzip2, children: &[] },
    ] },
    MagicEntry { type_name: "application/x-font-adobe-metric", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"StartFontMetrics"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-font-otf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"OTTO\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-font-printer-metric", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01"), children: &
      [
          Rule { offset: Offset::At(4), pattern: Pattern::Bytes(b"\x00\x00Copyr"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/x-font-ttf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00\x01\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-matroska", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x1aE\xdf\xa3"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mysql-misam-compressed-index", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xfe\x06"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xfe\x07"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mysql-misam-index", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xfe\x03"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xfe\x05"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-mysql-table-definition", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\x01\x07"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\x01\x08"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\x01\x09"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\x01\x0a"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\x01\x0b"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\x01\x0c"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sas-data", rules: &
    [
        Rule { offset: Offset::At(84), pattern: Pattern::Bytes(b"SAS FILE"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sas-data-v6", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SAS     6."), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SAS     7."), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SAS     8.0"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"SAS     9.0"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-sas-xport", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"HEADER RECORD*******LIBRARY HEADER RECORD!!!!!!!"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-stata-dta", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<stata_dta>"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-tar", rules: &
    [
        Rule { offset: Offset::At(257), pattern: Pattern::Bytes(b"ustar\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-tika-msoffice", rules: &
    [
        Rule { offset: Offset::Range(0, 8), pattern: Pattern::Bytes(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/ac3", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0bw"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/amr", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!AMR\x0a"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!AMR"), children: &[] },
    ] },
    MagicEntry { type_name: "image/vnd.zbrush.pcx", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0a"), children: &
      [
          Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"\x00"), children: &[] },
          Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"\x02"), children: &[] },
          Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"\x03"), children: &[] },
          Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"\x04"), children: &[] },
          Rule { offset: Offset::At(1), pattern: Pattern::Bytes(b"\x05"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "message/rfc822", rules: &
    [
        Rule { offset: Offset::Range(0, 1000), pattern: Pattern::Bytes(b"\x0aMessage-ID:"), children: &[] },
    ] },
    MagicEntry { type_name: "text/vtt", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT\x0d"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT\x0a"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xff"), children: &
      [
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"WEBVTT\x0d"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"WEBVTT\x0a"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xff"), children: &
      [
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"WEBVTT\x0d"), children: &[] },
          Rule { offset: Offset::At(2), pattern: Pattern::Bytes(b"WEBVTT\x0a"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf"), children: &
      [
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"WEBVTT\x0d"), children: &[] },
          Rule { offset: Offset::At(3), pattern: Pattern::Bytes(b"WEBVTT\x0a"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT FILE\x0d"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT FILE\x0a"), children: &[] },
    ] },
    MagicEntry { type_name: "application/inf", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"[version]"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"[strings]"), children: &[] },
    ] },
    MagicEntry { type_name: "application/x-bibtex-text-file", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%"), children: &
      [
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@article{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@book{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@inbook{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@incollection{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@inproceedings{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@manual{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@misc{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@preamble{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@phdthesis{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@string{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@techreport{"), children: &[] },
          Rule { offset: Offset::Range(2, 128), pattern: Pattern::Bytes(b"\x0a@unpublished{"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "application/xml", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"<!--"), children: &[] },
    ] },
    MagicEntry { type_name: "text/vtt", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT "), children: &
      [
          Rule { offset: Offset::Range(10, 50), pattern: Pattern::Bytes(b"\x0a\x0a"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT "), children: &
      [
          Rule { offset: Offset::Range(10, 50), pattern: Pattern::Bytes(b"\x0d\x0d"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"WEBVTT "), children: &
      [
          Rule { offset: Offset::Range(10, 50), pattern: Pattern::Bytes(b"\x0d\x0a\x0d\x0a"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "text/x-chdr", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#ifndef "), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-csrc", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#include "), children: &[] },
    ] },
    MagicEntry { type_name: "image/x-jp2-codestream", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xffO\xffQ"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-matlab", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%"), children: &
      [
          Rule { offset: Offset::Range(2, 120), pattern: Pattern::Bytes(b"\x0a%"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%"), children: &
      [
          Rule { offset: Offset::Range(2, 120), pattern: Pattern::Bytes(b"\x0d%"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"%%"), children: &[] },
    ] },
    MagicEntry { type_name: "application/pdf", rules: &
    [
        Rule { offset: Offset::Range(1, 512), pattern: Pattern::Bytes(b"%PDF-1."), children: &[] },
        Rule { offset: Offset::Range(1, 512), pattern: Pattern::Bytes(b"%PDF-2."), children: &[] },
    ] },
    MagicEntry { type_name: "application/vnd.msa-disk-image", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x0e\x0f"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/basic", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b".snd"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x03"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x04"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b".snd\x00\x00\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/midi", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"MThd"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-wav", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"RIFF"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"WAVE"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/x-adpcm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b".snd"), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x17"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/x-aiff", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FORM"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"AIFF"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FORM"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"AIFC"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FORM"), children: &
      [
          Rule { offset: Offset::At(8), pattern: Pattern::Bytes(b"8SVX"), children: &[] },
      ] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"FORM\x00"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/x-dec-adpcm", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00ds."), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x17"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "audio/x-dec-basic", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\x00ds."), children: &
      [
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x01"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x02"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x03"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x04"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x05"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x06"), children: &[] },
          Rule { offset: Offset::At(12), pattern: Pattern::Bytes(b"\x00\x00\x00\x07"), children: &[] },
      ] },
    ] },
    MagicEntry { type_name: "text/plain", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"This is TeX,"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"This is METAFONT,"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"/*"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"//"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b";;"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xfe\xff"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xff\xfe"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"\xef\xbb\xbf"), children: &[] },
    ] },
    MagicEntry { type_name: "text/x-makefile", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"# Makefile.in generated by"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!make"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/make"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/local/bin/make"), children: &[] },
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"#!/usr/bin/env make"), children: &[] },
    ] },
    MagicEntry { type_name: "audio/mpeg", rules: &
    [
        Rule { offset: Offset::At(0), pattern: Pattern::Bytes(b"ID3"), children: &[] },
    ] },
];

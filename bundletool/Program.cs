using System;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using LibBundle3;

// usage: list <regex> | extract <regex> <outdir> | patch <dirOnDisk> <nodePath>
var indexPath = Environment.GetEnvironmentVariable("POE_INDEX") ?? @"D:\SteamLibrary\steamapps\common\Path of Exile 2\Bundles2\_.index.bin";
using var index = new LibBundle3.Index(indexPath, false, null);
Console.Error.WriteLine($"unparsed: {index.ParsePaths()} of {index.Files.Count}");
if (args[0] == "patch" || args[0] == "dryrun") {
    // args[1] = folder on disk that mirrors bundle paths (e.g. ...\out), every file under it is written to the same path
    int hit = 0, miss = 0;
    foreach (var disk in Directory.EnumerateFiles(args[1], "*", SearchOption.AllDirectories)) {
        var rel = Path.GetRelativePath(args[1], disk).Replace('\\', '/');
        if (!index.TryGetFile(rel, out var rec)) { miss++; Console.Error.WriteLine("MISS " + rel); continue; }
        hit++;
        if (args[0] == "patch") rec.Write(File.ReadAllBytes(disk), false);
    }
    Console.Error.WriteLine($"found {hit}, missing {miss}");
    if (args[0] == "patch" && miss == 0) { index.Save(); Console.Error.WriteLine("index saved"); }
    return;
}
var re = new Regex(args[1], RegexOptions.IgnoreCase);
int c = 0; long total = 0;
foreach (var f in index.Files.Values) {
    if (f.Path == null || !re.IsMatch(f.Path)) continue;
    c++; total += f.Size;
    if (args[0] == "list") Console.WriteLine($"{f.Size}\t{f.Path}");
    else if (args[0] == "extract") {
        var outp = Path.Combine(args[2], f.Path.Replace('/', Path.DirectorySeparatorChar));
        Directory.CreateDirectory(Path.GetDirectoryName(outp));
        File.WriteAllBytes(outp, f.Read().ToArray());
    }
}
Console.Error.WriteLine($"{c} files, {total} bytes");

// Windows companion for the portable build. The game itself stays offline.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;

[DataContract]
internal sealed class Release
{
    [DataMember(Name = "tag_name", IsRequired = true)] internal string Tag { get; set; }
    [DataMember(Name = "draft", IsRequired = true)] internal bool Draft { get; set; }
    [DataMember(Name = "prerelease", IsRequired = true)] internal bool Prerelease { get; set; }
    [DataMember(Name = "assets", IsRequired = true)] internal Asset[] Assets { get; set; }

    internal Version Version { get; private set; }
    internal Asset Package { get; private set; }
    internal const string Releases = "https://github.com/" + Build.Repository + "/releases";

    internal void Validate(Version installed)
    {
        Version version;
        if (Draft || Prerelease || !Regex.IsMatch(Tag ?? "", @"\Av?[0-9]+\.[0-9]+\.[0-9]+\z")
            || !Version.TryParse(Tag.TrimStart('v'), out version) || Tag.TrimStart('v') != version.ToString())
            throw new InvalidDataException("Expected a stable release with a tag like v1.2.3.");
        Version = version;
        if (Version <= installed) return;

        var matches = (Assets ?? new Asset[0]).Where(a => a != null && a.Name == Build.Archive).ToArray();
        if (matches.Length != 1 || matches[0].State != "uploaded")
            throw new InvalidDataException("This release has no usable Windows ZIP yet. Try again later.");
        var asset = matches[0];
        if (asset.Size <= 0 || asset.Size > 128 * 1024 * 1024
            || !Regex.IsMatch(asset.Digest ?? "", @"\Asha256:[a-fA-F0-9]{64}\z"))
            throw new InvalidDataException("The release has no valid size or SHA-256 digest for the ZIP.");
        Package = asset;
    }
}

[DataContract]
internal sealed class Asset
{
    [DataMember(Name = "name")] internal string Name { get; set; }
    [DataMember(Name = "state")] internal string State { get; set; }
    [DataMember(Name = "size")] internal long Size { get; set; }
    [DataMember(Name = "digest")] internal string Digest { get; set; }
}

internal sealed class GitHub : IDisposable
{
    readonly HttpClient client;

    internal GitHub(HttpMessageHandler handler)
    {
        client = new HttpClient(handler) { MaxResponseContentBufferSize = 1024 * 1024 };
        client.DefaultRequestHeaders.UserAgent.ParseAdd("The-Agency-Updater");
    }

    public void Dispose() { client.Dispose(); }

    internal async Task<Release> Latest(Version installed, CancellationToken cancel)
    {
        const string url = "https://api.github.com/repos/" + Build.Repository + "/releases/latest";
        using (var response = await client.GetAsync(url, cancel))
        {
            if (response.StatusCode == HttpStatusCode.NotFound) return null;
            if (response.StatusCode == HttpStatusCode.Forbidden || (int)response.StatusCode == 429)
                throw new IOException("GitHub is limiting requests. Try again later.");
            response.EnsureSuccessStatusCode();
            using (var json = await response.Content.ReadAsStreamAsync())
            {
                var release = (Release)new DataContractJsonSerializer(typeof(Release)).ReadObject(json);
                if (release == null) throw new InvalidDataException("GitHub returned an empty release.");
                release.Validate(installed);
                return release;
            }
        }
    }

    internal async Task<MemoryStream> Download(Release release, IProgress<int> progress, CancellationToken cancel)
    {
        // Construct the URL from the validated tag, never a URL supplied by the release.
        var url = new Uri(Release.Releases + "/download/" + release.Tag + "/" + Build.Archive);
        for (int redirects = 0; redirects <= 3; redirects++)
        {
            using (var response = await client.GetAsync(url, HttpCompletionOption.ResponseHeadersRead, cancel))
            {
                if ((int)response.StatusCode >= 300 && (int)response.StatusCode < 400)
                {
                    url = response.Headers.Location;
                    if (url == null || !url.IsAbsoluteUri || url.Scheme != "https" || !url.IsDefaultPort
                        || !url.Host.EndsWith(".githubusercontent.com", StringComparison.OrdinalIgnoreCase))
                        throw new InvalidDataException("GitHub returned an unexpected download location.");
                    continue;
                }
                response.EnsureSuccessStatusCode();
                var size = (int)release.Package.Size;
                var zip = new MemoryStream(size);
                var buffer = new byte[81920];
                using (var stream = await response.Content.ReadAsStreamAsync())
                {
                    int count;
                    while ((count = await stream.ReadAsync(buffer, 0, buffer.Length, cancel)) != 0)
                    {
                        if (zip.Length + count > size)
                            throw new InvalidDataException("The download exceeded the expected size.");
                        zip.Write(buffer, 0, count);
                        progress.Report((int)(zip.Length * 100 / size));
                    }
                }
                if (zip.Length != size) throw new InvalidDataException("The download was incomplete.");
                zip.Position = 0;
                return zip;
            }
        }
        throw new InvalidDataException("GitHub redirected the download too many times.");
    }
}

internal static class Installer
{
    internal const string Game = "The Agency.exe";

    static void Stage(Release release, Stream zip, string stage)
    {
        using (var sha = SHA256.Create())
        {
            string actual = "sha256:" + BitConverter.ToString(sha.ComputeHash(zip)).Replace("-", "");
            if (!String.Equals(actual, release.Package.Digest, StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("The ZIP failed its SHA-256 check. Nothing was installed.");
        }
        zip.Position = 0;
        using (var archive = new ZipArchive(zip, ZipArchiveMode.Read, true))
        {
            const string invalid = "Unexpected package contents. Download the full Windows ZIP manually.";
            if (archive.Entries.Count != Build.Files.Length) throw new InvalidDataException(invalid);
            var buffer = new byte[81920];
            long remaining = 256 * 1024 * 1024;
            foreach (string name in Build.Files)
            {
                // Only use paths compiled into this updater, even for nested entries.
                var entry = archive.GetEntry(Build.Folder + "/" + name);
                if (entry == null || entry.Length <= 0 || entry.Length > remaining)
                    throw new InvalidDataException(invalid);
                remaining -= entry.Length;
                string path = Path.Combine(stage, name);
                Directory.CreateDirectory(Path.GetDirectoryName(path));
                using (var input = entry.Open())
                using (var output = File.Open(path, FileMode.CreateNew))
                {
                    int count;
                    while ((count = input.Read(buffer, 0, buffer.Length)) != 0)
                    {
                        if (output.Length + count > entry.Length) throw new InvalidDataException(invalid);
                        output.Write(buffer, 0, count);
                    }
                    if (output.Length != entry.Length) throw new InvalidDataException(invalid);
                }
            }
        }
        if (FileVersionInfo.GetVersionInfo(Path.Combine(stage, Build.Updater)).ProductVersion
            != release.Version.ToString())
            throw new InvalidDataException("The ZIP version does not match the release tag.");
    }

    internal static string Install(string root, Version installed, Release release, Stream zip)
    {
        string stage = Path.Combine(root, ".update-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(stage);
        try
        {
            Stage(release, zip, stage);
            // Serialize commits and reject a stale second updater window.
            using (new FileStream(Path.Combine(root, ".update.lock"), FileMode.CreateNew,
                                  FileAccess.Write, FileShare.None, 1, FileOptions.DeleteOnClose))
            {
                if (FileVersionInfo.GetVersionInfo(Path.Combine(root, Build.Updater)).ProductVersion
                    != installed.ToString() || release.Version <= installed)
                    throw new IOException("The installed version has changed. Reopen the updater.");
                try
                {
                    using (File.Open(Path.Combine(root, Game), FileMode.Open, FileAccess.ReadWrite, FileShare.None)) { }
                }
                catch (IOException error)
                {
                    throw new IOException("Close The Agency and check that the ZIP is fully extracted.", error);
                }
                return ReplaceFiles(root, stage, installed);
            }
        }
        finally { Directory.Delete(stage, true); }
    }

    static string ReplaceFiles(string root, string stage, Version installed)
    {
        string backup = Path.Combine(root, "Backup " + installed);
        for (int n = 2; Directory.Exists(backup) || File.Exists(backup); n++)
            backup = Path.Combine(root, "Backup " + installed + " (" + n + ")");
        string licenses = Path.Combine(root, "Licenses");
        if (Directory.Exists(licenses) && (File.GetAttributes(licenses) & FileAttributes.ReparsePoint) != 0)
            throw new IOException("The Licenses folder is a link. Extract the game to a new folder.");
        foreach (string name in Build.Files)
        {
            string path = Path.Combine(root, name);
            if (File.Exists(path) && (File.GetAttributes(path) & FileAttributes.ReparsePoint) != 0)
                throw new IOException("A game file is a link. Extract the game to a new folder.");
        }
        Directory.CreateDirectory(licenses);
        Directory.CreateDirectory(Path.Combine(backup, "Licenses"));
        var added = new HashSet<string>();
        try
        {
            foreach (string name in Build.Files)
            {
                string target = Path.Combine(root, name);
                string source = Path.Combine(stage, name);
                if (File.Exists(target))
                    File.Replace(source, target, Path.Combine(backup, name));
                else
                {
                    File.Move(source, target);
                    added.Add(name);
                }
            }
            return backup;
        }
        catch
        {
            // ReplaceFile can leave a backup even when it reports a failure.
            foreach (string name in Build.Files.Reverse())
            {
                string before = Path.Combine(backup, name);
                string target = Path.Combine(root, name);
                try
                {
                    if (added.Contains(name)) File.Delete(target);
                    else if (File.Exists(before))
                    {
                        if (File.Exists(target)) File.Replace(before, target, null);
                        else File.Move(before, target);
                    }
                }
                catch (Exception error)
                {
                    throw new IOException("Restore the remaining files from " + Path.GetFileName(backup) + ".", error);
                }
            }
            Directory.Delete(Path.Combine(backup, "Licenses"));
            Directory.Delete(backup);
            throw;
        }
    }
}

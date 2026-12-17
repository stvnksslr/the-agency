using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

internal sealed class UpdateWindow : Form
{
    readonly string root = AppDomain.CurrentDomain.BaseDirectory;
    readonly Version installed = Version.Parse(Application.ProductVersion);
    readonly GitHub github = new GitHub(new HttpClientHandler { AllowAutoRedirect = false });
    readonly Label heading = new Label { Bounds = new Rectangle(22, 153, 516, 38) };
    readonly Label detail = new Label { Bounds = new Rectangle(24, 198, 512, 64) };
    readonly Label version = new Label { Bounds = new Rectangle(24, 306, 220, 24) };
    readonly ProgressBar progress = new ProgressBar { Bounds = new Rectangle(26, 267, 508, 6) };
    readonly Button action = ButtonAt(378, 156, Color.FromArgb(255, 166, 110), Color.FromArgb(6, 17, 26));
    readonly Button close = ButtonAt(254, 112, Color.FromArgb(25, 49, 65), Color.FromArgb(255, 240, 212));
    CancellationTokenSource pending;
    Release offer;
    bool installing;

    [STAThread]
    static void Main()
    {
        ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new UpdateWindow());
    }

    static Button ButtonAt(int left, int width, Color background, Color text)
    {
        var button = new Button {
            Bounds = new Rectangle(left, 296, width, 42), BackColor = background, ForeColor = text,
            FlatStyle = FlatStyle.Flat, Cursor = Cursors.Hand, Font = new Font("Segoe UI", 10, FontStyle.Bold)
        };
        button.FlatAppearance.BorderSize = 0;
        return button;
    }

    internal UpdateWindow()
    {
        SuspendLayout();
        Text = "The Agency  /  Windows update";
        ClientSize = new Size(560, 364);
        StartPosition = FormStartPosition.CenterScreen;
        FormBorderStyle = FormBorderStyle.FixedSingle;
        MaximizeBox = false;
        ShowIcon = false;
        BackColor = Color.FromArgb(6, 17, 26);
        ForeColor = Color.FromArgb(255, 240, 212);
        Font = new Font("Segoe UI", 10.5f);
        var banner = new Panel { Bounds = new Rectangle(0, 0, 560, 130) };
        banner.Controls.Add(new PictureBox {
            Bounds = new Rectangle(0, -23, 560, 315), SizeMode = PictureBoxSizeMode.StretchImage,
            Image = Image.FromStream(typeof(UpdateWindow).Assembly.GetManifestResourceStream("arrival.png"))
        });
        heading.Font = new Font("Segoe UI", 16, FontStyle.Bold);
        detail.ForeColor = version.ForeColor = Color.FromArgb(172, 196, 201);
        version.Text = "Installed   v" + installed;
        Controls.AddRange(new Control[] { banner, heading, detail, progress, version, action, close });
        AutoScaleDimensions = new SizeF(96, 96);
        AutoScaleMode = AutoScaleMode.Dpi;
        CancelButton = close;
        close.Click += (sender, args) => Close();
        FormClosing += (sender, args) => {
            args.Cancel = installing || pending != null;
            if (pending != null && !installing) pending.Cancel();
        };
        FormClosed += (sender, args) => github.Dispose();
        Shown += Run;
        action.Click += Run;
        ResumeLayout();
    }

    void ShowStatus(string title, string message, string button = null)
    {
        heading.Text = title;
        detail.Text = message;
        action.Visible = button != null;
        action.Text = button;
        close.Enabled = !installing;
        close.Text = installing ? "Installing" : progress.Visible ? "Cancel" : "Close";
        if (button != null) action.Focus();
    }

    async Task Check(CancellationToken cancel)
    {
        progress.Style = ProgressBarStyle.Marquee;
        progress.Visible = true;
        ShowStatus("Checking for updates", "Looking for the latest Windows release on GitHub.");
        if (!File.Exists(Path.Combine(root, Installer.Game)))
            throw new IOException("Extract the complete ZIP and run this updater beside The Agency.exe.");
        var latest = await github.Latest(installed, cancel);
        progress.Visible = false;
        if (latest == null)
            ShowStatus("No public release yet", "You can keep playing the installed version. Check again later.", "Check again");
        else if (latest.Package == null)
            ShowStatus("You're up to date", "No newer Windows version is available on GitHub.", "Check again");
        else
        {
            offer = latest;
            ShowStatus("Version " + latest.Version + " is available",
                String.Format("Close the game before installing. The {0:0.0} MB download includes a new copy of the game. Your current files will be backed up.",
                              latest.Package.Size / 1000000.0), "Install update");
        }
    }

    async Task Install(Release release, CancellationToken cancel)
    {
        progress.Style = ProgressBarStyle.Continuous;
        progress.Value = 0;
        progress.Visible = true;
        ShowStatus("Downloading version " + release.Version, "Getting the Windows ZIP from GitHub.");
        var report = new Progress<int>(value => progress.Value = value);
        using (var zip = await github.Download(release, report, cancel))
        {
            cancel.ThrowIfCancellationRequested();
            installing = true;
            progress.Style = ProgressBarStyle.Marquee;
            ShowStatus("Verifying and installing", "Checking the ZIP and backing up your current files.");
            string backup = await Task.Run(() => Installer.Install(root, installed, release, zip));
            installing = false;
            progress.Visible = false;
            version.Text = "Installed   v" + release.Version;
            ShowStatus("Update complete", "Open The Agency.exe to play. The previous files are in the " +
                       Path.GetFileName(backup) + " folder beside the game.");
        }
    }

    async void Run(object sender, EventArgs args)
    {
        if (pending != null) return;
        var selected = offer;
        offer = null;
        pending = new CancellationTokenSource();
        pending.CancelAfter(TimeSpan.FromSeconds(selected == null ? 20 : 300));
        try
        {
            if (selected == null) await Check(pending.Token);
            else await Install(selected, pending.Token);
        }
        catch (Exception error)
        {
            installing = false;
            progress.Visible = false;
            string message = error is OperationCanceledException || error is HttpRequestException
                ? "Could not reach GitHub. Check your connection and try again."
                : error is UnauthorizedAccessException
                ? "Extract the ZIP to a folder you can write to, then try again."
                : error.Message;
            ShowStatus(selected == null ? "Could not check for updates" : "Could not install the update",
                       message, "Check again");
        }
        finally
        {
            bool canceled = pending.IsCancellationRequested;
            pending.Dispose();
            pending = null;
            if (canceled) Close();
        }
    }
}

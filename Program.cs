namespace MochiCursor;

internal static class Program
{
    private static PetAppContext? _activeContext;

    [STAThread]
    private static void Main(string[] args)
    {
        ApplicationConfiguration.Initialize();

        for (int i = 0; i < args.Length - 1; i++)
        {
            if (args[i] == "--render-samples")
            {
                string path = args[i + 1];
                SelfTest.RenderSamples(path);
                Console.WriteLine($"Wrote {path}");
                return;
            }
            if (args[i] == "--test-overlay")
            {
                string dir = args[i + 1];
                OverlayDiagnostics.Run(dir);
                return;
            }
            if (args[i] == "--e2e")
            {
                string dir = args[i + 1];
                OverlayDiagnostics.RunFullAppE2E(dir);
                return;
            }
        }

        using var mutex = new Mutex(true, @"Local\MochiCursor_SingleInstance_9E3B1C", out bool createdNew);
        if (!createdNew)
        {
            MessageBox.Show(
                $"Mochi Cursor is already running.\n\nFind the cat icon in your system tray, or press:\n  {HotkeyInfo.Settings}  Settings\n  {HotkeyInfo.Pause}  Pause / resume\n  {HotkeyInfo.Quit}  Quit",
                "Mochi Cursor",
                MessageBoxButtons.OK,
                MessageBoxIcon.Information);
            return;
        }

        GC.KeepAlive(mutex);

        Application.ThreadException += (_, e) =>
        {
            _activeContext?.ForceRestoreCursor();
            MessageBox.Show("Mochi Cursor recovered from an error: " + e.Exception.Message, "Mochi Cursor", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        };
        AppDomain.CurrentDomain.UnhandledException += (_, _) => _activeContext?.ForceRestoreCursor();

        using var ctx = new PetAppContext();
        _activeContext = ctx;
        Application.Run(ctx);
        _activeContext = null;
    }
}

namespace MochiCursor;

public static class HotkeyInfo
{
    public static string Pause { get; set; } = "Alt+Shift+P";
    public static string Meow { get; set; } = "Alt+Shift+M";
    public static string Settings { get; set; } = "Alt+Shift+O";
    public static string Sound { get; set; } = "Alt+Shift+S";
    public static string Quit { get; set; } = "Alt+Shift+Q";

    public static string HelpText =>
        $"Hotkeys (active)\n{Pause}  Pause / resume\n{Meow}  Meow on desktop\n{Settings}  Settings window\n{Sound}  Toggle sound\n{Quit}  Quit";
}

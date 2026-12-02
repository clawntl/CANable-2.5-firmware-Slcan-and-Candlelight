# Application Developer Manual – Slcan

> Converted from ElmüSoft's *User & Developer Manual* (original: [User & Developer Manual.htm](User%20%26%20Developer%20Manual.htm), online: <https://netcult.ch/elmue/CANable%20Firmware%20Update>) by `docs/convert_manual.py`. "I" in the text is ElmüSoft, the author of the firmware.

**Contents:**

- [Slcan Commands](#Slcan_Commands)
- [Slcan Responses and Events](#Slcan_Responses)
- [Slcan Version Info](#Slcan_Version_Info)
- [Slcan Packets](#Slcan_Packets)
- [Slcan Error Reports](#Slcan_Errors)
- [Slcan Initialization](#Slcan_Initialization)

---

<a name="Slcan_Manual"></a>

The Slcan firmware generates a USB CDC interface which appears as a **COM port** on Windows and as `ttyACM` device on Linux.

All commands and responses are sent as **ASCII** strings which is slow. See [Comparison](user-manual.md#Speed_Comparison).

For professional applications use Candlelight and not Slcan.

Slcan is **case sensitive**. The **first character** is the command, the **last character** is a carriage return.

<a name="Slcan_Commands"></a>

## Slcan Commands

<table class="DataNarrow" data-cellspacing="1">
<colgroup>
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
<col style="width: 20%" />
</colgroup>
<thead>
<tr class="header">
<th>Command</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<th>"A1\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Enable Auto Retransmission</th>
<th>Retransmit packets until they are acknowledged</th>
</tr>
<tr class="even">
<th>"A0\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Disable Auto Retransmission</th>
<th>Enable one shot mode</th>
</tr>
<tr class="odd">
<th>"C\r"</th>
<th>Open/Closed</th>
<th>legacy</th>
<th>Close the adapter</th>
<th>Shut down CAN connection, reset to default settings</th>
</tr>
<tr class="even">
<th>"L7\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable busload reports every 700 ms</th>
<th rowspan="2">L1: Report interval= 100 ms, L50: Interval= 5 seconds
Valid range of interval: 0 ... 100 (max 10 seconds)</th>
</tr>
<tr class="odd">
<th>"L0\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable busload reports</th>
</tr>
<tr class="even">
<th>"O\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Open adapter</th>
<th>Connect to CAN bus with the mode set by M0 / M1</th>
</tr>
<tr class="odd">
<th>"ON\r"</th>
<th>Closed</th>
<th>100</th>
<th>Open in normal mode</th>
<th>Ignore settings with M0 / M1</th>
</tr>
<tr class="even">
<th>"OS\r"</th>
<th>Closed</th>
<th>100</th>
<th>Open in silent mode</th>
<th>Ignore settings with M0 / M1</th>
</tr>
<tr class="odd">
<th>"OI\r"</th>
<th>Closed</th>
<th>100</th>
<th>Open in internal loopback mode</th>
<th>Ignore settings with M0 / M1</th>
</tr>
<tr class="even">
<th>"OE\r"</th>
<th>Closed</th>
<th>100</th>
<th>Open in external loopback mode</th>
<th>Ignore settings with M0 / M1</th>
</tr>
<tr class="odd">
<th>"V\r"</th>
<th>Open/Closed</th>
<th>legacy</th>
<th>Return detailed info: Version/Board/MCU/Limits</th>
<th>Returns multiple key/value pairs. See <a href="#Slcan_Version_Info">Version Info</a></th>
</tr>
<tr class="even">
<th>Set Modes</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="odd">
<th>"M1\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Enable silent mode</th>
<th>The next command "O\r" will open in bus monitoring mode</th>
</tr>
<tr class="even">
<th>"M0\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Disable silent mode</th>
<th>The next command "O\r" will open in normal mode</th>
</tr>
<tr class="odd">
<th>"MA\r"</th>
<th>Closed</th>
<th>100</th>
<th>Enable Auto Retransmission mode (same as A1)</th>
<th>Retransmit packets until they are acknowledged</th>
</tr>
<tr class="even">
<th>"Ma\r"</th>
<th>Closed</th>
<th>100</th>
<th>Disable Auto Retransmission mode (same as A0)</th>
<th>Enable one-shot mode</th>
</tr>
<tr class="odd">
<th>"MD\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable Debug Messages</th>
<th>Firmware sends string messages to the host</th>
</tr>
<tr class="even">
<th>"Md\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable Debug Messages</th>
<th>Do not send debug messages</th>
</tr>
<tr class="odd">
<th>"ME\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable CAN Error reports</th>
<th>CAN errors are sent to the host</th>
</tr>
<tr class="even">
<th>"Me\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable CAN Error reports</th>
<th>CAN error reporting is off (deprecated!)</th>
</tr>
<tr class="odd">
<th>"MF\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable advanced Feedback mode</th>
<th>Detailed error feedback is sent (see <a href="#Slcan_Responses">next table</a>)</th>
</tr>
<tr class="even">
<th>"Mf\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable legacy Feedback mode</th>
<th>Legacy Feedback is sent (CR / BEL)</th>
</tr>
<tr class="odd">
<th>"MI\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable Identify mode</th>
<th>The Rx/Tx LED's start blinking</th>
</tr>
<tr class="even">
<th>"Mi\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable Identify mode</th>
<th>The Rx/Tx LED's stop blinking</th>
</tr>
<tr class="odd">
<th>"MM\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable Tx echo report marker</th>
<th>Report all successfully sent packets with a marker</th>
</tr>
<tr class="even">
<th>"Mm\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable Tx echo report marker</th>
<th>No Tx Echo report (also Tx marker = 00 sends no echo)</th>
</tr>
<tr class="odd">
<th>"MR\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable 120 Ω Termination Resistor</th>
<th rowspan="2">Supported only by few boards</th>
</tr>
<tr class="even">
<th>"Mr\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable 120 Ω Termination Resistor</th>
</tr>
<tr class="odd">
<th>"MS\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable ESI report</th>
<th>Report the ESI flag of received CAN FD messages</th>
</tr>
<tr class="even">
<th>"Ms\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Disable ESI report</th>
<th>No ESI report</th>
</tr>
<tr class="odd">
<th>"MDEFMS\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable Debug, Error, Feedback, Echo, ESI reports</th>
<th>You can set all modes at once in one command</th>
</tr>
<tr class="even">
<th>Set Baudrates</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="odd">
<th>"S0\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 10 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="even">
<th>"S1\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 20 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="odd">
<th>"S2\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 50 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="even">
<th>"S3\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 100 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="odd">
<th>"S4\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 125 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="even">
<th>"S5\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 250 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="odd">
<th>"S6\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 500 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="even">
<th>"S7\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 800 kbaud</th>
<th>Samplepoint 75% (may not be precise)</th>
</tr>
<tr class="odd">
<th>"S8\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 1 Mbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="even">
<th>"S9\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set nominal baudrate 83.333 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="odd">
<th>"SA\r"</th>
<th>Closed</th>
<th>103</th>
<th>Set nominal baudrate 75 kbaud</th>
<th>Samplepoint 75% (may not be precise)</th>
</tr>
<tr class="even">
<th>"SB\r"</th>
<th>Closed</th>
<th>103</th>
<th>Set nominal baudrate 62.5 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="odd">
<th>"SC\r"</th>
<th>Closed</th>
<th>103</th>
<th>Set nominal baudrate 33.333 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="even">
<th>"SD\r"</th>
<th>Closed</th>
<th>103</th>
<th>Set nominal baudrate 5 kbaud</th>
<th>Samplepoint 75%</th>
</tr>
<tr class="odd">
<th>"Y0\r"</th>
<th>Closed</th>
<th>100</th>
<th>Set CAN FD data baudrate 500 kbaud</th>
<th>Samplepoint 75% <strong>  deprecated</strong></th>
</tr>
<tr class="even">
<th>"Y1\r"</th>
<th>Closed</th>
<th>100</th>
<th>Set CAN FD data baudrate 1 Mbaud</th>
<th>Samplepoint 75% <strong>  deprecated</strong></th>
</tr>
<tr class="odd">
<th>"Y2\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set CAN FD data baudrate 2 Mbaud</th>
<th>Samplepoint 75% <strong>  deprecated</strong></th>
</tr>
<tr class="even">
<th>"Y4\r"</th>
<th>Closed</th>
<th>100</th>
<th>Set CAN FD data baudrate 4 Mbaud</th>
<th>Samplepoint 75% <strong>  deprecated</strong></th>
</tr>
<tr class="odd">
<th>"Y5\r"</th>
<th>Closed</th>
<th>legacy</th>
<th>Set CAN FD data baudrate 5 Mbaud</th>
<th>Samplepoint 75% <strong>  deprecated</strong></th>
</tr>
<tr class="even">
<th>"Y8\r"</th>
<th>Closed</th>
<th>100</th>
<th>Set CAN FD data baudrate 8 Mbaud</th>
<th>Samplepoint 50% (75% does not work) <strong>deprecated</strong></th>
</tr>
<tr class="odd">
<th>"s4,69,10,7\r"</th>
<th>Closed</th>
<th>100</th>
<th>Set nominal bitrate: Prescaler=4,<br />
Seg1=69, Seg2=10, Synchr. Jump Width=7</th>
<th>Set 500 kbaud, Samplepoint 87.5%<br />
See <a href="user-manual.md#Sample_Baud">Samplepoint</a></th>
</tr>
<tr class="even">
<th>"y4,9,10,7\r"</th>
<th>Closed</th>
<th>100</th>
<th>Set data bitrate: Prescaler=4,<br />
Seg1=9, Seg2=10, Synchr. Jump Width=7</th>
<th>Set 2 Mbaud, Samplepoint 50%<br />
See <a href="user-manual.md#Sample_Baud">Samplepoint</a></th>
</tr>
<tr class="odd">
<th>Host Filters</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="even">
<th>"F7E8,7FF\r"</th>
<th>Closed</th>
<th>100</th>
<th>Host mask filter for only one ID: 7E8 (11 bit)</th>
<th rowspan="3">You can set up to <strong>8 mask filters</strong> separated by semicolons.
11 bit and 29 bit filters can be mixed.</th>
</tr>
<tr class="odd">
<th>"F18DA00F1,1FFF00FF\r"</th>
<th>Closed</th>
<th>100</th>
<th>Host mask filter for 256 IDs: 18DAXXF1 (29 bit)</th>
</tr>
<tr class="even">
<th>"F7E0,7F0;720,7F0;730,7F0\r"</th>
<th>Closed</th>
<th>100</th>
<th>3 host filters for 16 IDs each: 7EX, 72X and 73X</th>
</tr>
<tr class="odd">
<th>"f\r"</th>
<th>Closed</th>
<th>100</th>
<th>Clear all <a href="user-manual.md#Filter">host filters</a></th>
<th>Remove all host filters</th>
</tr>
<tr class="even">
<th>Bridge Filters</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="odd">
<th>"F:P0A=7E0,7F0&gt;1\r"</th>
<th>Open/Closed</th>
<th>104</th>
<th>Set Pass filter Nº 0x0A = forward to channel 1</th>
<th>Forward CAN ID's 7E0 ... 7EF</th>
</tr>
<tr class="even">
<th>"F:B12=7E5,7FF&gt;1\r"</th>
<th>Open/Closed</th>
<th>104</th>
<th>Set Block filter Nº 0x12 = block on channel 1</th>
<th>Block CAN ID 7E5</th>
</tr>
<tr class="odd">
<th>"f:07\r"</th>
<th>Open/Closed</th>
<th>104</th>
<th>Clear filter Nº 0x07 (Pass or Block)</th>
<th>Remove current filter at index 7</th>
</tr>
<tr class="even">
<th>"f:FF\r"</th>
<th>Open/Closed</th>
<th>104</th>
<th>Clear all <a href="user-manual.md#Bridge">bridge filters</a></th>
<th>Turn off bridge mode</th>
</tr>
<tr class="odd">
<th>Special Commands</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="even">
<th>"*Boot0:Off\r"</th>
<th>Closed</th>
<th>100</th>
<th>Disable pin BOOT0 of STM32<strong>G4</strong>xx processors</th>
<th>See <a href="user-manual.md#Hardware">Hardware Misdesign</a></th>
</tr>
<tr class="odd">
<th>"*Boot0:?\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Request status of pin BOOT0</th>
<th>returns "+1\r" if enabled or "+0\r" if disabled</th>
</tr>
<tr class="even">
<th>"*DFU\r"</th>
<th>Open/Closed</th>
<th>100</th>
<th>Enable pin BOOT0 and enter DFU mode</th>
<th>If feedback = <code>FBK_ResetRequired</code>: Reconnect USB cable!</th>
</tr>
<tr class="odd">
<th>"*Flash:XX=Data\r"</th>
<th>Open/Closed</th>
<th>102</th>
<th>Writes data to <a href="user-manual.md#RW_Flash">flash memory</a> user segment XX</th>
<th>"*Flash:00=48656C6C6F\r" writes "Hello" to segment 0</th>
</tr>
<tr class="even">
<th>"*Flash:XX?\r"</th>
<th>Open/Closed</th>
<th>102</th>
<th>Reads data from <a href="user-manual.md#RW_Flash">flash memory</a> user segment XX</th>
<th>"*Flash:00?\r" returns "+48656C6C6F\r"</th>
</tr>
<tr class="odd">
<th>Transmit Packets</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="even">
<th>"txxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send classic packet with 11 bit ID</th>
<th>Bits: None     See <a href="#Slcan_Packets">Slcan Packets</a></th>
</tr>
<tr class="odd">
<th>"Txxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send classic packet with 29 bit ID</th>
<th>Bits: IDE</th>
</tr>
<tr class="even">
<th>"rxxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send Remote Transmission Request with 11 bit ID</th>
<th>Bits: RTR</th>
</tr>
<tr class="odd">
<th>"Rxxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send Remote Transmission Request with 29 bit ID</th>
<th>Bits: RTR + IDE</th>
</tr>
<tr class="even">
<th>"dxxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send CAN FD packet, 11 bit, no baudrate switch</th>
<th>Bits: FDF</th>
</tr>
<tr class="odd">
<th>"Dxxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send CAN FD packet, 29 bit, no baudrate switch</th>
<th>Bits: FDF + IDE</th>
</tr>
<tr class="even">
<th>"bxxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send CAN FD packet, 11 bit with baudrate switch</th>
<th>Bits: FDF + BRS</th>
</tr>
<tr class="odd">
<th>"Bxxxxxxxxx\r"</th>
<th>Open</th>
<th>legacy</th>
<th>Send CAN FD packet, 29 bit with baudrate switch</th>
<th>Bits: FDF + BRS + IDE</th>
</tr>
<tr class="even">
<th>CAN Channel</th>
<th>Condition</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="odd">
<th>"command\r"</th>
<th>----</th>
<th>legacy</th>
<th>Destination is CAN channel 1</th>
<th>All adapters</th>
</tr>
<tr class="even">
<th>"&amp;command\r"</th>
<th>----</th>
<th>101</th>
<th>Destination is CAN channel 2</th>
<th>Only for multi-channel adapters</th>
</tr>
<tr class="odd">
<th>"$command\r"</th>
<th>----</th>
<th>101</th>
<th>Destination is CAN channel 3</th>
<th>Only for multi-channel adapters</th>
</tr>
</tbody>
</table>

**ATTENTION:** Do not use the commands `S` and `Y` for CAN FD. They do not allow to chose the correct samplepoint.

You can use them to make tests between 2 adapters on your desk, but not if you want to connect to a **real CAN FD bus**.

If you want to connect for example to a car that uses CAN FD, you MUST know the TWO samplepoints that the CAN bus uses.

Then you must calculate the Prescaler, Segment 1 and Segment 2 for the required baudrates and samplepoints and use commands `s` and `y`.

If you connect with wrong settings to a CAN FD bus you will get **Bus Passive** or even **Bus Off** errors. Read chapter [Baudrates](user-manual.md#Sample_Baud).

<a name="Slcan_Responses"></a>

## Slcan Responses and Events

If advanced feedback mode has not been enabled with command `MF` the firmware operates in legacy feedback mode.

In **legacy feedback mode** the firmware returns a single character: Carriage Return (0x0D) for success or BEL (0x07) for error.

<table class="DataNarrow" data-cellspacing="1">
<colgroup>
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
</colgroup>
<thead>
<tr class="header">
<th>Legacy Feedback</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<th>"\r"     (CR character)</th>
<th>105</th>
<th>The command has executed successfully</th>
<th>Sent if advanced feedback mode is OFF</th>
</tr>
<tr class="even">
<th>"\x07" (BEL character)</th>
<th>105</th>
<th>The command has failed</th>
<th>Sent if advanced feedback mode is OFF</th>
</tr>
<tr class="odd">
<th>Advanced Feedback</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="even">
<th>"#\r"</th>
<th>100</th>
<th>The command has executed successfully</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#1\r"</th>
<th>100</th>
<th>The command is invalid</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>"#2\r"</th>
<th>100</th>
<th>A parameter of the command is invalid</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#3\r"</th>
<th>100</th>
<th>The command reqires the adapter to be open</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>"#4\r"</th>
<th>100</th>
<th>The command reqires the adapter to be closed</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#5\r"</th>
<th>100</th>
<th>The HAL from ST Microelectronics reported an error</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>"#6\r"</th>
<th>100</th>
<th>The feature is not supported by the board / not implemented</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#7\r"</th>
<th>100</th>
<th>The CAN Tx Buffer is full (no ACK received, 67 packets waiting)</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>"#8\r"</th>
<th>100</th>
<th>CAN bus is off (a severe CAN error has occurred)</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#9\r"</th>
<th>100</th>
<th>Sending packets is not possible in silent mode</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>"#:\r"</th>
<th>100</th>
<th>The required baudrate has not been set</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#;\r"</th>
<th>100</th>
<th>Programming the Option Bytes in flash memory failed</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>"#&lt;\r"</th>
<th>100</th>
<th>Please reconnect the USB cable, a hardware reset is required</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="odd">
<th>"#=\r"</th>
<th>102</th>
<th>A parameter is outside the valid range</th>
<th>Requires advanced feedback mode (MF)</th>
</tr>
<tr class="even">
<th>Response</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="odd">
<th>"+Text\r"</th>
<th>100</th>
<th>The firmware sends a plain text response to a command</th>
<th>Used by commands "*Boot0:?\r" and "V\r"</th>
</tr>
<tr class="even">
<th>"+Hex Data\r"</th>
<th>102</th>
<th>The firmware sends a hex byte response to a command</th>
<th>Used by command "*Flash:XX?\r"</th>
</tr>
<tr class="odd">
<th>Event</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="even">
<th>"&gt;Message\r"</th>
<th>100</th>
<th>The firmware sends a debug message (plain text)</th>
<th>Requires Debug Messages to be enabled</th>
</tr>
<tr class="odd">
<th>"Exxxxxxxx\r"</th>
<th>100</th>
<th>The firmware reports the CAN Error Status. See <a href="#Slcan_Errors">Slcan Errors</a></th>
<th>Requires CAN Error Reports to be enabled</th>
</tr>
<tr class="even">
<th>"L27\r"</th>
<th>100</th>
<th>The firmware has calculated a busload of 27%.<br />
If the busload is zero, no report is sent.</th>
<th>Requires Busload Reports to be enabled</th>
</tr>
<tr class="odd">
<th>"M3C\r"</th>
<th>100</th>
<th>The firmware reports the Tx echo marker 0x3C. See <a href="#Slcan_Packets">Slcan Packets</a></th>
<th>Requires Tx Echo Report markers to be enabled</th>
</tr>
<tr class="even">
<th>Rx Packets</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="odd">
<th>"txxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received classic packet with 11 bit ID</th>
<th>Bits: None     See <a href="#Slcan_Packets">Slcan Packets</a></th>
</tr>
<tr class="even">
<th>"Txxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received classic packet with 29 bit ID</th>
<th>Bits: IDE</th>
</tr>
<tr class="odd">
<th>"rxxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received Remote Transmission Request with 11 bit ID</th>
<th>Bits: RTR</th>
</tr>
<tr class="even">
<th>"Rxxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received Remote Transmission Request with 29 bit ID</th>
<th>Bits: RTR + IDE</th>
</tr>
<tr class="odd">
<th>"dxxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received CAN FD packet, 11 bit, no baudrate switch</th>
<th>Bits: FDF</th>
</tr>
<tr class="even">
<th>"Dxxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received CAN FD packet, 29 bit, no baudrate switch</th>
<th>Bits: FDF + IDE</th>
</tr>
<tr class="odd">
<th>"bxxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received CAN FD packet, 11 bit with baudrate switch</th>
<th>Bits: FDF + BRS</th>
</tr>
<tr class="even">
<th>"Bxxxxxxxxx\r"</th>
<th>legacy</th>
<th>Received CAN FD packet, 29 bit with baudrate switch</th>
<th>Bits: FDF + BRS + IDE</th>
</tr>
<tr class="odd">
<th>CAN Channel</th>
<th>Version</th>
<th>Meaning</th>
<th>Comment</th>
</tr>
<tr class="even">
<th>"response\r"</th>
<th>legacy</th>
<th>Origin is CAN channel 1</th>
<th>All adapters</th>
</tr>
<tr class="odd">
<th>"&amp;response\r"</th>
<th>101</th>
<th>Origin is CAN channel 2</th>
<th>Only for multi-channel adapters</th>
</tr>
<tr class="even">
<th>"$response\r"</th>
<th>101</th>
<th>Origin is CAN channel 3</th>
<th>Only for multi-channel adapters</th>
</tr>
</tbody>
</table>

<a name="Slcan_Version_Info"></a>

## Slcan Version Info

In the new firmware the command `"V\r"` returns one string with **multiple key/value pairs** separatad by **tab characters**.

It starts with a **plus character** that indicates a command response with text content, rather than a feedback response (#).

|                                       |
|---------------------------------------|
| +Board: Multiboard\t                  |
| MCU: STM32G431\t                      |
| DevID: 1128\t                         |
| Firmware: 2427156\t                   |
| Slcan: 103\t                          |
| Clock: 160\t                          |
| Channels: 1\t                         |
| Quartz: No\t                          |
| Limits: 512,256,128,128,32,32,16,16\t |
| HAL: 1.2.5\t                          |
| Serial: 206249E3946306550\r           |

Split this string at each tab character ('\t') and then each part at the colon. You get 7 key/value pairs:

<table class="DataTable">
<colgroup>
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
<col style="width: 25%" />
</colgroup>
<thead>
<tr class="header">
<th>Key</th>
<th>Value</th>
<th>Version</th>
<th>Comment</th>
</tr>
</thead>
<tbody>
<tr class="odd">
<td>Board</td>
<td>Multiboard</td>
<td>100</td>
<td>This defines for which board the firmware was compiled.
It may not match the real hardware if the user has uploaded the wrong firmware.
See <a href="user-manual.md#FirmwareVersions">Firmware Versions</a></td>
</tr>
<tr class="even">
<td>MCU</td>
<td>STM32G431</td>
<td>100</td>
<td>This defines for which processor the firmware was compiled.
It may not match the real processor if the user has uploaded the wrong firmware.
See <a href="user-manual.md#FirmwareVersions">Firmware Versions</a></td>
</tr>
<tr class="odd">
<td>DevID</td>
<td>1128</td>
<td>100</td>
<td>This is the "Device ID" of the real processor. Convert 1128 to hex and you get 0x468.
Each <strong>processor serie</strong> is identified by a unique "Device ID".
In the <a href="https://www.st.com/resource/en/reference_manual/dm00355726.pdf">Reference Manual</a> from ST Microelectronics you find these identifiers:
0x468 = Category 2 devices (STM32G431, STM32G441)
0x469 = Category 3 devices (STM32G471, STM32G473, STM32G474, STM32G483, STM32G484)
0x479 = Category 4 devices (STM32G491, STM32G4A1)</td>
</tr>
<tr class="even">
<td>Firmware</td>
<td>2427156</td>
<td>100</td>
<td>The legacy firmware has returned completely meaningless version numbers like "ba6b1dd".
Here you get a <strong>version</strong> number that indicates <strong>the date</strong> when the firmware was created.
Convert to hex and you get the BCD version 0x250914, which means 14th september of 2025.</td>
</tr>
<tr class="odd">
<td>Slcan</td>
<td>103</td>
<td>100</td>
<td>This is the <strong>version</strong> of the Slcan module that you see in the tables above in column 'Version'.
Use the <a href="firmware-development.md#Slcan_Versions">Slcan Version</a> to detect which features are available in the firmware.</td>
</tr>
<tr class="even">
<td>Clock</td>
<td>160</td>
<td>100</td>
<td>The CAN clock is 160 MHz
You need this value to calculate <a href="user-manual.md#Sample_Baud">Baudrate and Samplepoint</a></td>
</tr>
<tr class="odd">
<td>Channels</td>
<td>1</td>
<td>101</td>
<td>The count of CAN channels (always 1, if not a multi-channel board).</td>
</tr>
<tr class="even">
<td>Quartz</td>
<td>No</td>
<td>101</td>
<td>'Yes' if the board has a quartz and the correct firmware has been uploaded.
'No' if the board has no quartz or the wrong firmware has been uploaded.
If the board has no quartz, the processor's RC oscillator with only 1% precision is used.</td>
</tr>
<tr class="odd">
<td>Limits</td>
<td>512,256,128,128,<br />
32,32,16,16</td>
<td>100</td>
<td>These 8 values are the <strong>upper limits</strong> for the bitrate commands 's' and 'y'.
Each processor has different limits for Prescaler, Segment1, Segment2 and Synchr. Jump Width.
Nominal baudrate: max Prescaler= 512, max Seg1 = 256, max Seg2= 128, max SJW = 128
FD Data baudrate: max Prescaler= 32, max Seg1 = 32, max Seg2= 16, max SJW = 16
You need these values to calculate <a href="user-manual.md#Sample_Baud">Baudrate and Samplepoint</a></td>
</tr>
<tr class="even">
<td>HAL</td>
<td>1.2.5</td>
<td>103</td>
<td>The version of the HAL (Hardware Abstraction Layer) that the firmware uses.</td>
</tr>
<tr class="odd">
<td>Serial</td>
<td>206249E3946306550</td>
<td>102</td>
<td>The serial number of the processor. STM guarantees that this is unique.</td>
</tr>
</tbody>
</table>

<a name="Slcan_Packets"></a>

## Slcan Packets

All packets are transmitted using this pattern:

- **Channel**: empty, &, \$
- **Packet type**: T, t, R, r, D, d, B or b (see tables above)
- **CAN ID**: 3 digits for 11 bit or 8 digits for 29 bit CAN ID
- **DLC**: 1 digit (count of data bytes)
  Classic packets: DLC = '0' to '8',
  CAN FD: '8'= 8 byte, '9'= 12 bytes, 'A'= 16 bytes, 'B'= 20 byte, 'C'= 24 bytes, 'D'= 32 bytes, 'E'= 48 byte, 'F'= 64 byte.
- **Data bytes**: Classic packets: 0 to 8, CAN FD: 8 to 64 bytes.
- only for Rx packets and only if ****ESI**** reporting is enabled: a character 'S' if the sending node is error passive.
- only for Tx packets and only if Tx ****Echo Markers**** are enabled: a 2 digit marker.
  The marker in the Tx packet must be \> 0 otherwise no echo is sent.

| Direction | Packet                                   | Slcan                             | Comment                        |
|-----------|------------------------------------------|-----------------------------------|--------------------------------|
| Both      | 18AABBCC: 11 22 33 44 55                 | "T18AABBCC51122334455\r"          | Classic, 29 bit ID             |
| Both      | 7E0: 11 22 33 44 55 66 77 88 99 AA BB CC | "d7E09112233445566778899AABBCC\r" | CAN FD, 11 bit, FDF            |
| Receive   | 7E0: 11 22 33 44 55 66 77 88             | "b7E081122334455667788**S**\r"    | FDF, BRS, **ESI**              |
| Transmit  | 7E0: 11 22 33 44 55 66                   | "t7E06112233445566**3F**\r"       | Marker = **3F** (00 = no echo) |
| Both      | 101: AA BB CC DD EE FF                   | "t1016AABBCCDDEEFF\r"             | CAN channel 1                  |
| Both      | 101: AA BB CC DD EE FF                   | "&t1016AABBCCDDEEFF\r"            | CAN channel 2                  |
| Both      | 101: AA BB CC DD EE FF                   | "\$t1016AABBCCDDEEFF\r"           | CAN channel 3                  |

**ATTENTION:** If there are any additional characters behind the packet data, this is a syntax error.

<a name="Marker_Example"></a>

**Example:**

|                                                             |
|-------------------------------------------------------------|
| Tx: "t7E061122334455663F\r" \<—— send packet with marker 3F |
| Rx: "#\r" \<—— receive command feedback (Success)           |
| Rx: "M3F\r" \<—— receive echo marker 3F                     |

<a name="Slcan_Errors"></a>

## Slcan Error Reports

When CAN Error Reports are enabled you get an error report only if at least one error is present.

Errors are sent immediately, after 100 ms or after 3 seconds as explained [above](user-manual.md#CAN_Errors).

An error report is always of the form "Exxxxxxxx\r" and consists of 5 parts:

Digit

Meaning

Value

1

Bus Status

'0' = Bus Active

'1' = Warning Level

'2' = Bus Passive

'3' = Bus Off

2

Last Protocol Error

'0' = None

'1' = Bit stuffing error

'2' = Frame format error

'3' = No ACK received

'4' = Recessive bit error

'5' = Dominant bit error

'6' = CRC error

3 + 4

Firmware Error Flags

0x00 = None

0x01 = Rx Failed

0x02 = Tx Failed

0x04 = CAN Tx buffer overflow

0x08 = USB IN buffer overflow

0x10 = Tx Timeout

Multiple flags may be combined

5 + 6

Tx Error Count

0 ... 255 errors

7 + 8

Rx Error Count

0 ... 255 errors

**Example:** "E231080**0C**\r" means:

Bus is passive, No ACK received, Tx Timeout, 128 Tx Errors, 12 Rx Errors

<a name="Slcan_Initialization"></a>

## Slcan Initialization

When connecting to a CANable 2.5 adapter you should follow this sequence:

1.  Send command "\rC\r" to **close the device** if it is till open.
    But this command has also another purpose: It **resets all internal variables** in the firmware to their default.
    Baudrates and all modes are reset (back to legacy), reports turned off, filters removed, Rx/Tx buffers are emptied.
    **ATTENTION:** The command 'Close' is the only command that does **not send a feedback**, although feedbacks are enabled.
    The purpose is that you can always send this as the first command and don't have to wait for a feedback.
    When you connect to a CANable you don't know if the user has connected a legacy device or a CANable 2.5
    Additionally the firmware cannot know at this moment if you will enable feedback mode later or not.
    Therefore the command 'Close' behaves exactly as the legacy command: It never sends a feedback.
2.  Send command "V\r" to get the [Version String](#Slcan_Version_Info).
    Split the response string at the **tab characters**.
    When you get **7 parts** or more you are communicating with a CANable 2.5, otherwise it is a legacy firmware.
    If you don't support legacy devices show an error message, otherwise switch to legacy mode.
    If it is a CANable 2.5 use the **Slcan Version Number** (100 or higher) to check which features are available.
3.  Send command "MF\r" to enable **feedback mode** (or "MADEFMS\r" with all the other modes that you need)
    This will be the first command that sends a feedback.
    From now on you must wait for the feedback "#\r" and check for errors before sending the next command.
4.  Send command 'S' or 's' to set the **nominal** [baudrate](user-manual.md#Sample_Baud).
5.  If you also send command 'Y' or 'y' to set the **data baudrate**, the firmware will switch automatically into CAN FD mode.
6.  Now you can optionally set [filters](user-manual.md#Filter)
7.  Finally execute command "ON\r" to **open** the device in normal mode.

<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 33%" />
<col style="width: 33%" />
</colgroup>
<tbody>
<tr class="odd">
<td><table class="TblImage">
<tbody>
<tr class="odd">
<td style="text-align: center;"><strong>RS232 Terminal</strong></td>
</tr>
<tr class="even">
<td style="text-align: center;"><img src="images/HudEcuHacker%20RS232%20Terminal%20Slcan.png" width="186" height="160" alt="CANable 2.0 diagram" /></td>
</tr>
<tr class="odd">
<td class="Center" style="text-align: center;"><a href="images/HudEcuHacker%20RS232%20Terminal%20Slcan.png">Show full size</a></td>
</tr>
</tbody>
</table></td>
<td> </td>
<td>Here you see the initialization sequence sent manually to the adapter.
Use the <strong>RS232 Terminal</strong> in HUD ECU Hacker.
The <strong>baudrate</strong> that you enter to open the COM port is irrelevant.
The port runs always with maximum USB speed (12 MBit).</td>
</tr>
</tbody>
</table>

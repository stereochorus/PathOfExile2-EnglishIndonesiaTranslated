import re
# Columns to translate into Indonesian. Everything else stays English (names of items, skills, mods, areas, NPCs, etc.).
DIALOGUE = {
    'npctextaudio': ['Text'],
    'npctalkdialoguetextaudio': ['Text'],
    'charactertextaudio': ['Text'],
    'uitalktext': ['Text'],
}
UI = {
    'clientstrings': ['Text', 'XBoxText', 'XBoxText2', 'PlaystationText'],
    'clientstrings2': ['Text', 'XBoxText'],
    'backenderrors': ['Text'],
    'queststates': ['Text', 'Message', 'MapPinsText'],
    'quest': ['Name'],
    'tips': ['Text', 'TextXBox'],
    'notifications': ['Message'],
    'completionnotifications': ['Title', 'Description'],
    'characterpaneltabs': ['Text'],
    'commands': ['Description'],
    'gamepadbuttonbindaction': ['Name', 'Description'],
    'mobiletutorial': ['Text'],
}
# clientstrings rows whose Id matches this stay English (item tooltip labels, object/chest names,
# league names, area title cards) so gameplay terms and Ctrl+C item text match the English game.
CLIENTSTRINGS_KEEP = re.compile(r'^(ItemDisplay|ObjectDisplayText|WeaponClassDisplay|ItemClass|League|ItemPopup|ItemProperty|Rarity|TitleCard|Microtransaction|PlayerTradeWhisper|TradeWhisper)')

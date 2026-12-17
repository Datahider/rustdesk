import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_hbb/consts.dart';

void main() {
  test('Oberdesk build replaces user-visible RustDesk product references', () {
    expect(
      applyProductBranding(
        'Install RustDesk to control UAC windows',
        source: 'install_tip',
        oberdesk: true,
      ),
      'Install Oberdesk Remote to control UAC windows',
    );
  });

  test('upstream build retains RustDesk product references', () {
    expect(
      applyProductBranding(
        'Install RustDesk',
        source: 'install_tip',
        oberdesk: false,
      ),
      'Install RustDesk',
    );
  });

  test('Oberdesk build retains required RustDesk attribution', () {
    expect(
      applyProductBranding(
        'Powered by RustDesk',
        source: 'powered_by_me',
        oberdesk: true,
      ),
      'Powered by RustDesk',
    );
  });

  test('Russian Oberdesk copy is selected from the current locale', () {
    expect(isRussianLocale('ru_RU'), isTrue);
    expect(isRussianLocale('en_US'), isFalse);
  });
}

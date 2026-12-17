import 'package:flutter/material.dart';
import 'package:flutter_hbb/consts.dart';

const sidebarColor =
    kOberdeskBuild ? Color(0xFF141A23) : Color(0xFF0C6AF6);
const backgroundStartColor =
    kOberdeskBuild ? Color(0xFF10151D) : Color(0xFF0583EA);
const backgroundEndColor =
    kOberdeskBuild ? Color(0xFF141A23) : Color(0xFF0697EA);

class DesktopTitleBar extends StatelessWidget {
  final Widget? child;

  const DesktopTitleBar({Key? key, this.child}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: const BoxDecoration(
        gradient: LinearGradient(
            begin: Alignment.topCenter,
            end: Alignment.bottomCenter,
            colors: [backgroundStartColor, backgroundEndColor],
            stops: [0.0, 1.0]),
      ),
      child: Row(
        children: [
          Expanded(
            child: child ?? Offstage(),
          )
        ],
      ),
    );
  }
}

#include "gz.hh"

#include <iostream>

static bool g_quiet = false;

void SetQuiet(bool _quiet)
{
  g_quiet = _quiet;
}

//////////////////////////////////////////////////
extern "C" void cmdVerbosity(const int _verbosity)
{
  std::cout << "cmdVerbosity called with verbosity: " << _verbosity << std::endl;
  if (_verbosity == 0)
  {
    SetQuiet(true);
    std::cout << "SetQuiet to true" << std::endl;
  } else
  {
    std::cout << "SetQuiet to false" << std::endl;
  }
}
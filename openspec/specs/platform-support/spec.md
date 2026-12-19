# Platform Support Specification

## Purpose

GameBridge targets local Windows-game execution on Apple Silicon Macs while allowing portable development and testing on Windows.

## Requirements

### Requirement: Identify the current host platform

The application SHALL report the host operating system and CPU architecture accurately. Host detection SHALL distinguish a Windows development host from a supported macOS execution host.

#### Scenario: Running on Apple Silicon macOS
- **WHEN** GameBridge runs on an Apple Silicon Mac
- **THEN** the application identifies macOS and the arm64 architecture
- **AND** platform-specific runtime capabilities may be evaluated for that host

#### Scenario: Running on Windows during development
- **WHEN** GameBridge runs on Windows
- **THEN** the application identifies Windows as a development host
- **AND** it does not claim that GameBridge can execute Windows games through its macOS compatibility runtime

### Requirement: Keep host-specific functionality isolated

The application SHALL isolate host-specific operations so portable application logic can be developed and tested on Windows without claiming that macOS-only capabilities are available.

#### Scenario: A macOS-only capability is requested on Windows
- **WHEN** a caller requests a capability that requires macOS or Apple Silicon
- **THEN** the application reports that the capability is unsupported on the current host
- **AND** it does not silently substitute unrelated Windows behavior

## Overview

A lightweight, in-memory key-value database written in Rust that exposes a simple TCP protocol and is designed with extensibility, concurrency, and maintainability in mind.

## Goals

## MVP Features

## Planned Features

## Architecture 

                +------------------+
                |      Client      |
                +---------+--------+
                          |
                     TCP Connection
                          |
                          v
                +------------------+
                |  Network Layer   |
                +---------+--------+
                          |
                          v
                +------------------+
                | Command Parser   |
                +---------+--------+
                          |
                     Command Enum
                          |
                          v
                +------------------+
                |   Dispatcher     |
                +---------+--------+
                          |
                          v
                +------------------+
                | Storage Engine   |
                +---------+--------+
                          |
                     HashMap (MVP)
                          |
                          v
                +------------------+
                | Response Builder |
                +---------+--------+
                          |
                          v
                +------------------+
                |      Client      |
                +------------------+